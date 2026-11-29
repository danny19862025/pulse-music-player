//! Pure DSP building blocks. None of these run on the real-time audio thread.

use serde::{Deserialize, Serialize};

// ───────────────────────────── ReplayGain ─────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ReplayGainMode {
    Off,
    Track,
    #[default]
    Album,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayGainSettings {
    pub mode: ReplayGainMode,
    /// Added to the tag gain, in dB.
    pub preamp_db: f32,
    /// Gain for files with no ReplayGain tags, in dB.
    pub untagged_db: f32,
    /// Lower the gain so the tagged peak never exceeds full scale.
    pub prevent_clipping: bool,
}

impl Default for ReplayGainSettings {
    fn default() -> Self {
        Self { mode: ReplayGainMode::Album, preamp_db: 0.0, untagged_db: -6.0, prevent_clipping: true }
    }
}

/// ReplayGain tags for one track.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GainTags {
    pub track_gain: Option<f32>,
    pub track_peak: Option<f32>,
    pub album_gain: Option<f32>,
    pub album_peak: Option<f32>,
}

/// Linear gain to apply to a track. Album mode falls back to track values, and vice versa.
pub fn replaygain_factor(s: &ReplayGainSettings, t: &GainTags) -> f32 {
    let (gain, peak) = match s.mode {
        ReplayGainMode::Off => return 1.0,
        ReplayGainMode::Track => (t.track_gain.or(t.album_gain), t.track_peak.or(t.album_peak)),
        ReplayGainMode::Album => (t.album_gain.or(t.track_gain), t.album_peak.or(t.track_peak)),
    };
    let db = match gain {
        Some(g) => g + s.preamp_db,
        None => s.untagged_db,
    };
    let mut factor = db_to_linear(db);
    if s.prevent_clipping
        && gain.is_some()
        && let Some(p) = peak.filter(|p| *p > 0.0)
    {
        factor = factor.min(1.0 / p);
    }
    factor
}

pub fn db_to_linear(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

// ───────────────────────────── Equaliser ─────────────────────────────

pub const EQ_BANDS_HZ: [f32; 10] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
const EQ_Q: f32 = 1.41;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EqSettings {
    pub enabled: bool,
    /// Gain per band in dB, -12..=12.
    pub gains_db: [f32; 10],
    /// Applied before the bands to leave headroom for boosts, in dB (≤ 0).
    pub preamp_db: f32,
}

/// RBJ-cookbook peaking biquad (transposed direct form II).
#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn peaking(rate: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let a = 10f32.powf(gain_db / 40.0);
        let w0 = std::f32::consts::TAU * freq / rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos = w0.cos();
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: (-2.0 * cos) / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: (-2.0 * cos) / a0,
            a2: (1.0 - alpha / a) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

pub struct Equalizer {
    channels: usize,
    preamp: f32,
    /// filters[channel][active band]
    filters: Vec<Vec<Biquad>>,
}

impl Equalizer {
    pub fn new(settings: &EqSettings, rate: u32, channels: usize) -> Self {
        let mut eq = Self { channels, preamp: 1.0, filters: vec![] };
        eq.configure(settings, rate);
        eq
    }

    /// Recompute coefficients. Filter state is reset, which is inaudible at normal levels.
    pub fn configure(&mut self, s: &EqSettings, rate: u32) {
        let nyquist = rate as f32 / 2.0;
        let bands: Vec<Biquad> = if s.enabled {
            EQ_BANDS_HZ
                .iter()
                .zip(s.gains_db)
                .filter(|(f, g)| g.abs() > 0.01 && **f < nyquist * 0.9)
                .map(|(f, g)| Biquad::peaking(rate as f32, *f, EQ_Q, g.clamp(-12.0, 12.0)))
                .collect()
        } else {
            vec![]
        };
        self.preamp = if s.enabled { db_to_linear(s.preamp_db.min(0.0)) } else { 1.0 };
        self.filters = vec![bands; self.channels];
    }

    pub fn is_bypassed(&self) -> bool {
        self.filters.first().is_none_or(Vec::is_empty) && self.preamp == 1.0
    }

    /// Process interleaved samples in place.
    pub fn process(&mut self, buf: &mut [f32]) {
        if self.is_bypassed() {
            return;
        }
        for frame in buf.chunks_exact_mut(self.channels) {
            for (ch, s) in frame.iter_mut().enumerate() {
                let mut v = *s * self.preamp;
                for f in &mut self.filters[ch] {
                    v = f.process(v);
                }
                *s = v;
            }
        }
    }
}

// ───────────────────────────── Crossfade ─────────────────────────────

/// Equal-power gains (outgoing, incoming) at progress `t` in 0..=1.
pub fn crossfade_gains(t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    (t.cos(), t.sin())
}

// ───────────────────────────── Channels ─────────────────────────────

/// Map interleaved `src` (src_ch channels) to `out_ch` channels, appending to `out`.
/// Mono is copied to every output channel; stereo → mono is averaged;
/// otherwise extra input channels are dropped and missing ones repeat from the start.
pub fn map_channels(src: &[f32], src_ch: usize, out_ch: usize, out: &mut Vec<f32>) {
    if src_ch == out_ch {
        out.extend_from_slice(src);
        return;
    }
    out.reserve(src.len() / src_ch * out_ch);
    for frame in src.chunks_exact(src_ch) {
        if out_ch == 1 {
            out.push(frame.iter().sum::<f32>() / src_ch as f32);
        } else {
            for c in 0..out_ch {
                out.push(frame[c % src_ch]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn replaygain_modes_and_fallbacks() {
        let tags =
            GainTags { track_gain: Some(-3.0), track_peak: Some(0.5), album_gain: Some(-6.0), album_peak: Some(0.5) };
        let mut s = ReplayGainSettings::default();
        assert!(close(replaygain_factor(&s, &tags), db_to_linear(-6.0)));
        s.mode = ReplayGainMode::Track;
        assert!(close(replaygain_factor(&s, &tags), db_to_linear(-3.0)));
        s.mode = ReplayGainMode::Off;
        assert_eq!(replaygain_factor(&s, &tags), 1.0);

        // Album mode with only track tags falls back to track gain.
        s.mode = ReplayGainMode::Album;
        let track_only = GainTags { track_gain: Some(-2.0), ..Default::default() };
        assert!(close(replaygain_factor(&s, &track_only), db_to_linear(-2.0)));

        // Untagged files use the fallback gain.
        assert!(close(replaygain_factor(&s, &GainTags::default()), db_to_linear(-6.0)));
    }

    #[test]
    fn replaygain_clipping_prevention_caps_gain_by_peak() {
        let tags = GainTags { album_gain: Some(6.0), album_peak: Some(0.9), ..Default::default() };
        let mut s = ReplayGainSettings::default();
        assert!(close(replaygain_factor(&s, &tags), 1.0 / 0.9));
        s.prevent_clipping = false;
        assert!(close(replaygain_factor(&s, &tags), db_to_linear(6.0)));
    }

    fn sine(freq: f32, rate: u32, n: usize) -> Vec<f32> {
        (0..n).map(|i| (i as f32 * freq * std::f32::consts::TAU / rate as f32).sin()).collect()
    }

    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn eq_boosts_only_around_its_band() {
        let rate = 48_000;
        let mut gains = [0.0; 10];
        gains[5] = 12.0; // 1 kHz
        let s = EqSettings { enabled: true, gains_db: gains, preamp_db: 0.0 };

        let mut at_band = sine(1000.0, rate, 48_000);
        Equalizer::new(&s, rate, 1).process(&mut at_band);
        let mut far = sine(60.0, rate, 48_000);
        Equalizer::new(&s, rate, 1).process(&mut far);

        let base = rms(&sine(1000.0, rate, 48_000));
        let boost_db = 20.0 * (rms(&at_band[4800..]) / base).log10();
        let far_db = 20.0 * (rms(&far[4800..]) / base).log10();
        assert!((boost_db - 12.0).abs() < 0.5, "boost {boost_db} dB");
        assert!(far_db.abs() < 0.5, "leak {far_db} dB");
    }

    #[test]
    fn disabled_or_flat_eq_is_bit_exact() {
        let input = sine(440.0, 44_100, 1000);
        for s in [EqSettings::default(), EqSettings { enabled: true, ..Default::default() }] {
            let mut buf = input.clone();
            let mut eq = Equalizer::new(&s, 44_100, 1);
            assert!(eq.is_bypassed());
            eq.process(&mut buf);
            assert_eq!(buf, input);
        }
    }

    #[test]
    fn crossfade_is_equal_power() {
        for i in 0..=10 {
            let (a, b) = crossfade_gains(i as f32 / 10.0);
            assert!(close(a * a + b * b, 1.0));
        }
        assert_eq!(crossfade_gains(0.0).1, 0.0);
        assert!(close(crossfade_gains(1.0).0, 0.0));
    }

    #[test]
    fn channel_mapping() {
        let mut out = vec![];
        map_channels(&[0.1, 0.2], 1, 2, &mut out);
        assert_eq!(out, [0.1, 0.1, 0.2, 0.2]);
        out.clear();
        map_channels(&[0.2, 0.4], 2, 1, &mut out);
        assert!(close(out[0], 0.3));
        out.clear();
        map_channels(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 6, 2, &mut out);
        assert_eq!(out, [1.0, 2.0]);
    }
}
