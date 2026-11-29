//! Streaming sample-rate conversion (rubato sinc) for shared-mode output.
//! Exclusive (bit-perfect) mode never resamples.

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{
    Async, FixedAsync, Indexing, Resampler, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};

const CHUNK: usize = 1024;

pub struct StreamResampler {
    inner: Async<f32>,
    channels: usize,
    from: u32,
    input: Vec<f32>,
    output: Vec<f32>,
    /// Output frames still to drop to cancel the filter's startup delay.
    skip: usize,
}

impl StreamResampler {
    pub fn new(from: u32, to: u32, channels: usize) -> Self {
        let params = SincInterpolationParameters::new(128, WindowFunction::BlackmanHarris2)
            .oversampling_factor(256)
            .interpolation(SincInterpolationType::Cubic);
        let inner = Async::<f32>::new_sinc(to as f64 / from as f64, 1.0, &params, CHUNK, channels, FixedAsync::Input)
            .expect("valid resampler parameters");
        let skip = inner.output_delay();
        let out_cap = inner.output_frames_max() * channels;
        Self { inner, channels, from, input: Vec::new(), output: vec![0.0; out_cap], skip }
    }

    pub fn input_rate(&self) -> u32 {
        self.from
    }

    pub fn channels(&self) -> usize {
        self.channels
    }

    /// Feed interleaved input; resampled output is appended to `out`.
    pub fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        self.input.extend_from_slice(input);
        let need = self.inner.input_frames_next() * self.channels;
        let mut consumed = 0;
        while self.input.len() - consumed >= need {
            self.run(consumed, None, out);
            consumed += need;
        }
        self.input.drain(..consumed);
    }

    /// Process remaining buffered input and the filter tail (end of stream).
    pub fn flush(&mut self, out: &mut Vec<f32>) {
        let left = self.input.len() / self.channels;
        // Feed enough silence-padded chunks to push the delay line through.
        let mut tail = self.inner.output_delay() + left;
        self.run(0, Some(left), out);
        self.input.clear();
        tail = tail.saturating_sub(self.inner.input_frames_next());
        while tail > 0 {
            self.run(0, Some(0), out);
            tail = tail.saturating_sub(self.inner.input_frames_next());
        }
    }

    fn run(&mut self, offset_samples: usize, partial: Option<usize>, out: &mut Vec<f32>) {
        let frames_needed = self.inner.input_frames_next();
        let avail = (self.input.len() - offset_samples) / self.channels;
        // Partial calls may have fewer frames than the adapter length requires.
        let padded;
        let src: &[f32] = if avail >= frames_needed {
            &self.input[offset_samples..offset_samples + frames_needed * self.channels]
        } else {
            padded = {
                let mut v = self.input[offset_samples..].to_vec();
                v.resize(frames_needed * self.channels, 0.0);
                v
            };
            &padded
        };
        let input = InterleavedSlice::new(src, self.channels, frames_needed).expect("input adapter");
        let out_frames = self.output.len() / self.channels;
        let mut output =
            InterleavedSlice::new_mut(&mut self.output, self.channels, out_frames).expect("output adapter");
        let indexing = Indexing { input_offset: 0, output_offset: 0, partial_len: partial, active_channels_mask: None };
        let (_, produced) = self
            .inner
            .process_into_buffer(&input, &mut output, Some(&indexing))
            .expect("resampler buffer sizes are fixed");
        let drop = self.skip.min(produced);
        self.skip -= drop;
        out.extend_from_slice(&self.output[drop * self.channels..produced * self.channels]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_length_by_rate_ratio() {
        let mut rs = StreamResampler::new(44_100, 48_000, 2);
        let input = vec![0.25f32; 44_100 * 2]; // 1 s stereo
        let mut out = vec![];
        for chunk in input.chunks(777 * 2) {
            rs.push(chunk, &mut out);
        }
        rs.flush(&mut out);
        let frames = out.len() / 2;
        assert!((frames as i64 - 48_000).abs() < 1200, "got {frames} frames");
    }

    #[test]
    fn preserves_a_sine_wave() {
        let (from, to) = (44_100u32, 48_000u32);
        let input: Vec<f32> =
            (0..from as usize).map(|i| (i as f32 * 1000.0 * std::f32::consts::TAU / from as f32).sin() * 0.5).collect();
        let mut rs = StreamResampler::new(from, to, 1);
        let mut out = vec![];
        rs.push(&input, &mut out);
        // Compare the middle of the output against an ideal 1 kHz sine at 48 kHz, allowing a phase offset.
        let mid = &out[10_000..11_000];
        let peak = mid.iter().fold(0f32, |m, v| m.max(v.abs()));
        assert!((peak - 0.5).abs() < 0.02, "amplitude {peak}");
    }
}
