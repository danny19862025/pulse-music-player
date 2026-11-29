//! Turns a sequence of tracks into one continuous stream at the output
//! format: decoding, ReplayGain, channel mapping, resampling, gapless joins,
//! crossfades and EQ. Has no threads or devices, so it is tested offline.

use std::path::PathBuf;

use serde::Serialize;

use super::decoder::Decoder;
use super::dsp::{self, EqSettings, Equalizer, GainTags, ReplayGainSettings};
use super::resample::StreamResampler;

/// One entry to play. `entry_id` identifies the queue slot (the same track can be queued twice).
#[derive(Debug, Clone, PartialEq)]
pub struct PlayItem {
    pub entry_id: u64,
    pub track_id: i64,
    pub path: PathBuf,
    pub gain: GainTags,
    /// Album identity + track number decide "next track on the same album" (never crossfaded).
    pub album: Option<String>,
    pub track_no: Option<u32>,
    /// Set for tracks streamed from your media server; `path` is then unused.
    pub remote: Option<super::http_stream::RemoteSpec>,
}

impl PlayItem {
    fn continues_album(&self, next: &PlayItem) -> bool {
        match (&self.album, &next.album, self.track_no, next.track_no) {
            (Some(a), Some(b), Some(x), Some(y)) => a == b && y == x + 1,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputFormat {
    pub rate: u32,
    pub channels: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenderSettings {
    pub replaygain: ReplayGainSettings,
    pub eq: EqSettings,
    /// Crossfade length in seconds; 0 = gapless.
    pub crossfade_secs: f32,
    /// Bit-perfect: no gain, EQ, resampling or crossfade; output format follows the file.
    pub bit_perfect: bool,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self { replaygain: Default::default(), eq: Default::default(), crossfade_secs: 0.0, bit_perfect: false }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RenderEvent {
    /// `entry` became audible at output frame `at_frame`, starting `offset_secs` into the track.
    Started { entry_id: u64, at_frame: u64, offset_secs: f64 },
    /// The next item needs a different output format (bit-perfect only).
    /// Rendering pauses until `set_output_format` is called.
    FormatChange(OutputFormat),
    /// Nothing left to play; all audio has been rendered.
    EndOfQueue,
    /// An item could not be played and was skipped.
    Failed { entry_id: u64, error: String },
}

struct Voice {
    item: PlayItem,
    dec: Decoder,
    gain: f32,
    rs: Option<StreamResampler>,
    /// Ready samples at the output format.
    ready: Vec<f32>,
    ready_pos: usize,
    decoded_eof: bool,
    scratch: Vec<f32>,
    mapped: Vec<f32>,
}

impl Voice {
    fn source_rate(&self) -> u32 {
        self.dec.sample_rate()
    }

    fn available(&self) -> usize {
        self.ready.len() - self.ready_pos
    }

    /// Frames of the track left to render (estimate), at the output rate.
    fn remaining_out_frames(&self, out: OutputFormat) -> Option<u64> {
        let total = self.dec.total_frames()?;
        let left_src = total.saturating_sub(self.dec.position_frames());
        let ratio = out.rate as f64 / self.source_rate() as f64;
        Some((left_src as f64 * ratio) as u64 + (self.available() / out.channels) as u64)
    }

    /// Decode until at least `want` samples are ready or the track ends.
    /// The resampler is *not* flushed at end of file: the caller either hands it
    /// to the next track (gapless) or flushes its tail (see `Renderer::advance_after_end`).
    fn fill(&mut self, want: usize, out: OutputFormat) {
        if self.ready_pos > 0 && self.ready_pos == self.ready.len() {
            self.ready.clear();
            self.ready_pos = 0;
        }
        while self.available() < want && !self.decoded_eof {
            let n = self.dec.read(&mut self.scratch);
            if n == 0 {
                self.decoded_eof = true;
                break;
            }
            self.mapped.clear();
            dsp::map_channels(&self.scratch[..n], self.dec.channels(), out.channels, &mut self.mapped);
            if self.gain != 1.0 {
                for s in &mut self.mapped {
                    *s *= self.gain;
                }
            }
            match &mut self.rs {
                Some(rs) => rs.push(&self.mapped, &mut self.ready),
                None => self.ready.extend_from_slice(&self.mapped),
            }
        }
    }

    /// Flush the resampler tail into the ready buffer (end of this voice).
    fn flush_tail(&mut self) {
        if let Some(mut rs) = self.rs.take() {
            rs.flush(&mut self.ready);
        }
    }

    fn take(&mut self, n: usize) -> &[f32] {
        let n = n.min(self.available());
        let s = &self.ready[self.ready_pos..self.ready_pos + n];
        self.ready_pos += n;
        s
    }

    fn finished(&self) -> bool {
        self.decoded_eof && self.available() == 0
    }
}

pub struct Renderer {
    settings: RenderSettings,
    format: OutputFormat,
    eq: Equalizer,
    current: Option<Voice>,
    /// Incoming voice during a crossfade.
    incoming: Option<Voice>,
    fade_pos: u64,
    fade_len: u64,
    next: Option<PlayItem>,
    /// Output frames rendered so far.
    frames_out: u64,
    /// Output frame the next rendered sample will have (frames_out + frames rendered in the current call).
    cursor: u64,
    waiting_for_format: bool,
    events: Vec<RenderEvent>,
    mix: Vec<f32>,
}

const READ_CHUNK: usize = 4096;

impl Renderer {
    pub fn new(format: OutputFormat, settings: RenderSettings) -> Self {
        let eq = Equalizer::new(&settings.eq, format.rate, format.channels);
        Self {
            settings,
            format,
            eq,
            current: None,
            incoming: None,
            fade_pos: 0,
            fade_len: 0,
            next: None,
            frames_out: 0,
            cursor: 0,
            waiting_for_format: false,
            events: vec![],
            mix: vec![],
        }
    }

    pub fn format(&self) -> OutputFormat {
        self.format
    }

    pub fn settings(&self) -> &RenderSettings {
        &self.settings
    }

    pub fn frames_out(&self) -> u64 {
        self.frames_out
    }

    pub fn is_idle(&self) -> bool {
        self.current.is_none() && self.next.is_none()
    }

    pub fn current_entry(&self) -> Option<u64> {
        self.incoming.as_ref().or(self.current.as_ref()).map(|v| v.item.entry_id)
    }

    pub fn set_settings(&mut self, s: RenderSettings) {
        if s.eq != self.settings.eq {
            self.eq.configure(&s.eq, self.format.rate);
        }
        self.settings = s;
    }

    /// Change output format (after a device reopen). Existing voices are rebuilt.
    pub fn set_output_format(&mut self, format: OutputFormat) {
        self.format = format;
        self.eq = Equalizer::new(&self.settings.eq, format.rate, format.channels);
        self.waiting_for_format = false;
        if let Some(v) = &mut self.current {
            v.rs = make_resampler(v.source_rate(), format, &self.settings);
        }
    }

    /// Set what plays after the current item (None = stop after it).
    pub fn set_next(&mut self, item: Option<PlayItem>) {
        self.next = item;
    }

    /// Start `item` immediately, dropping whatever was playing.
    pub fn play_now(&mut self, item: PlayItem, offset_secs: f64) {
        self.current = None;
        self.incoming = None;
        self.waiting_for_format = false;
        self.start_voice(item, offset_secs);
    }

    pub fn stop(&mut self) {
        self.current = None;
        self.incoming = None;
        self.next = None;
        self.waiting_for_format = false;
    }

    /// Seek within the current track. Returns the actual position.
    pub fn seek(&mut self, secs: f64) -> Option<f64> {
        // A crossfade in progress collapses onto the incoming track.
        if let Some(inc) = self.incoming.take() {
            self.current = Some(inc);
        }
        let format = self.format;
        let v = self.current.as_mut()?;
        let actual = v.dec.seek(secs).ok()?;
        v.ready.clear();
        v.ready_pos = 0;
        v.decoded_eof = false;
        v.rs = make_resampler(v.source_rate(), format, &self.settings);
        self.events.push(RenderEvent::Started {
            entry_id: v.item.entry_id,
            at_frame: self.cursor,
            offset_secs: actual,
        });
        Some(actual)
    }

    /// Mark that the output has been flushed: frame counting restarts from `frames`.
    pub fn reset_frame_clock(&mut self, frames: u64) {
        self.frames_out = frames;
        self.cursor = frames;
    }

    pub fn take_events(&mut self) -> Vec<RenderEvent> {
        std::mem::take(&mut self.events)
    }

    /// Render up to `frames` frames, appending to `out`. Returns frames rendered (0 = idle or waiting).
    pub fn render(&mut self, out: &mut Vec<f32>, frames: usize) -> usize {
        if self.waiting_for_format {
            return 0;
        }
        let ch = self.format.channels;
        let want = frames * ch;
        let start_len = out.len();

        while out.len() - start_len < want {
            self.cursor = self.frames_out + ((out.len() - start_len) / ch) as u64;
            if self.current.is_none() {
                match self.next.take() {
                    Some(item) => {
                        if !self.start_voice(item, 0.0) {
                            continue;
                        }
                        if self.waiting_for_format {
                            break;
                        }
                    }
                    None => break,
                }
            }

            self.maybe_begin_crossfade();
            let need = want - (out.len() - start_len);
            let produced =
                if self.incoming.is_some() { self.render_fade(out, need) } else { self.render_single(out, need) };

            if produced == 0 && self.current.as_ref().is_some_and(Voice::finished) {
                self.advance_after_end();
                if self.current.is_none() && self.next.is_none() {
                    self.events.push(RenderEvent::EndOfQueue);
                    break;
                }
            } else if produced == 0 {
                break;
            }
        }

        let rendered = &mut out[start_len..];
        if !self.settings.bit_perfect {
            self.eq.process(rendered);
            for s in rendered.iter_mut() {
                *s = s.clamp(-1.0, 1.0);
            }
        }
        let n = rendered.len() / ch;
        self.frames_out += n as u64;
        self.cursor = self.frames_out;
        n
    }

    fn render_single(&mut self, out: &mut Vec<f32>, need: usize) -> usize {
        let format = self.format;
        let v = self.current.as_mut().expect("current voice");
        v.fill(need.min(READ_CHUNK * 4), format);
        let s = v.take(need);
        out.extend_from_slice(s);
        s.len()
    }

    fn render_fade(&mut self, out: &mut Vec<f32>, need: usize) -> usize {
        let format = self.format;
        let ch = format.channels;
        let cur = self.current.as_mut().expect("current");
        let inc = self.incoming.as_mut().expect("incoming");
        let need = need.min(READ_CHUNK * ch);
        cur.fill(need, format);
        if cur.decoded_eof {
            cur.flush_tail();
        }
        inc.fill(need, format);
        let n = inc.available().min(need);
        if n == 0 {
            // Incoming ended immediately; fall back to it as current.
            self.finish_fade();
            return 0;
        }
        self.mix.clear();
        self.mix.extend_from_slice(inc.take(n));
        let out_part = cur.take(n).to_vec();
        for f in 0..n / ch {
            let t = (self.fade_pos + f as u64) as f32 / self.fade_len.max(1) as f32;
            let (g_out, g_in) = dsp::crossfade_gains(t);
            for c in 0..ch {
                let i = f * ch + c;
                let o = out_part.get(i).copied().unwrap_or(0.0);
                self.mix[i] = self.mix[i] * g_in + o * g_out;
            }
        }
        self.fade_pos += (n / ch) as u64;
        out.extend_from_slice(&self.mix);
        if self.fade_pos >= self.fade_len || cur.finished() {
            self.finish_fade();
        }
        n
    }

    fn finish_fade(&mut self) {
        if let Some(inc) = self.incoming.take() {
            self.current = Some(inc);
        }
    }

    fn should_crossfade(&self, cur: &PlayItem, next: &PlayItem) -> bool {
        self.settings.crossfade_secs > 0.0 && !self.settings.bit_perfect && !cur.continues_album(next)
    }

    fn maybe_begin_crossfade(&mut self) {
        if self.incoming.is_some() {
            return;
        }
        let (Some(cur), Some(next)) = (&self.current, &self.next) else { return };
        if !self.should_crossfade(&cur.item, next) {
            return;
        }
        let fade = (self.settings.crossfade_secs * self.format.rate as f32) as u64;
        let Some(remaining) = cur.remaining_out_frames(self.format) else { return };
        if remaining > fade {
            return;
        }
        let item = self.next.take().expect("checked");
        match self.open_voice(item.clone(), 0.0) {
            Ok(v) => {
                self.fade_len = remaining.max(1);
                self.fade_pos = 0;
                self.events.push(RenderEvent::Started {
                    entry_id: item.entry_id,
                    at_frame: self.cursor,
                    offset_secs: 0.0,
                });
                self.incoming = Some(v);
            }
            Err(e) => self.events.push(RenderEvent::Failed { entry_id: item.entry_id, error: e }),
        }
    }

    /// The current voice has played everything it decoded: hand over to the next item.
    ///
    /// Gapless: if the next track has the same source rate, it takes over the running
    /// resampler, so the filter sees one continuous signal across the boundary. Otherwise
    /// the old resampler's tail is flushed and played first, so nothing is lost.
    fn advance_after_end(&mut self) {
        let Some(mut prev) = self.current.take() else { return };
        let tail_rs = prev.rs.take();
        let Some(item) = self.next.take() else {
            if let Some(mut rs) = tail_rs {
                rs.flush(&mut prev.ready);
                self.current = Some(prev); // plays the tail, then finishes for real
            }
            return;
        };
        match self.open_voice(item.clone(), 0.0) {
            Ok(mut v) => {
                if let Some(mut rs) = tail_rs {
                    if rs.input_rate() == v.source_rate() && rs.channels() == self.format.channels {
                        v.rs = Some(rs);
                    } else {
                        let mut tail = Vec::new();
                        rs.flush(&mut tail);
                        v.ready.splice(0..0, tail);
                    }
                }
                self.install(v, 0.0);
            }
            Err(e) => self.events.push(RenderEvent::Failed { entry_id: item.entry_id, error: e }),
        }
    }

    /// Open and install a voice as current. Returns false if it failed (event emitted).
    fn start_voice(&mut self, item: PlayItem, offset: f64) -> bool {
        match self.open_voice(item.clone(), offset) {
            Ok(v) => {
                self.install(v, offset);
                true
            }
            Err(e) => {
                self.events.push(RenderEvent::Failed { entry_id: item.entry_id, error: e });
                false
            }
        }
    }

    fn install(&mut self, v: Voice, offset: f64) {
        if self.settings.bit_perfect {
            let wanted = OutputFormat { rate: v.source_rate(), channels: v.dec.channels() };
            if wanted != self.format {
                self.events.push(RenderEvent::FormatChange(wanted));
                self.waiting_for_format = true;
            }
        }
        self.events.push(RenderEvent::Started {
            entry_id: v.item.entry_id,
            at_frame: self.cursor,
            offset_secs: offset,
        });
        self.current = Some(v);
    }

    fn open_voice(&self, item: PlayItem, offset: f64) -> Result<Voice, String> {
        let mut dec = match &item.remote {
            Some(spec) => Decoder::open_remote(spec),
            None => Decoder::open(&item.path),
        }
        .map_err(|e| e.to_string())?;
        if offset > 0.0 {
            dec.seek(offset).map_err(|e| e.to_string())?;
        }
        let gain =
            if self.settings.bit_perfect { 1.0 } else { dsp::replaygain_factor(&self.settings.replaygain, &item.gain) };
        let rate = dec.sample_rate();
        let rs = make_resampler(rate, self.format, &self.settings);
        Ok(Voice {
            item,
            dec,
            gain,
            rs,
            ready: Vec::new(),
            ready_pos: 0,
            decoded_eof: false,
            scratch: vec![0.0; READ_CHUNK * 8],
            mapped: Vec::new(),
        })
    }
}

fn make_resampler(source_rate: u32, out: OutputFormat, s: &RenderSettings) -> Option<StreamResampler> {
    (!s.bit_perfect && source_rate != out.rate).then(|| StreamResampler::new(source_rate, out.rate, out.channels))
}
