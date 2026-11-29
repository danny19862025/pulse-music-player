//! File decoding with symphonia. Gapless trimming (encoder delay/padding) is
//! handled by symphonia when the container provides it.

use std::fs::File;
use std::path::Path;

use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::Time;

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("cannot open file: {0}")]
    Io(#[from] std::io::Error),
    #[error("unsupported or corrupt file: {0}")]
    Unsupported(String),
}

impl From<SymError> for DecodeError {
    fn from(e: SymError) -> Self {
        Self::Unsupported(e.to_string())
    }
}

pub struct Decoder {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    rate: u32,
    channels: usize,
    total_frames: Option<u64>,
    /// Decoded samples not yet handed out.
    pending: Vec<f32>,
    pending_pos: usize,
    /// Frames handed out so far (position in the track).
    position: u64,
    eof: bool,
}

impl Decoder {
    pub fn open(path: &Path) -> Result<Self, DecodeError> {
        let file = File::open(path)?;
        Self::open_source(Box::new(file), path.extension().and_then(|e| e.to_str()))
    }

    /// Stream a track from your media server (see http_stream.rs).
    pub fn open_remote(spec: &super::http_stream::RemoteSpec) -> Result<Self, DecodeError> {
        let s = super::http_stream::HttpStream::open(spec)?;
        Self::open_source(Box::new(s), spec.ext.as_deref())
    }

    fn open_source(source: Box<dyn symphonia::core::io::MediaSource>, ext: Option<&str>) -> Result<Self, DecodeError> {
        let mss = MediaSourceStream::new(source, Default::default());
        let mut hint = Hint::new();
        if let Some(ext) = ext {
            hint.with_extension(ext);
        }
        let format =
            symphonia::default::get_probe().probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())?;
        let track =
            format.default_track(TrackType::Audio).ok_or_else(|| DecodeError::Unsupported("no audio track".into()))?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| DecodeError::Unsupported("no audio codec parameters".into()))?
            .clone();
        let decoder = symphonia::default::get_codecs().make_audio_decoder(&params, &AudioDecoderOptions::default())?;
        let rate = params.sample_rate.ok_or_else(|| DecodeError::Unsupported("unknown sample rate".into()))?;
        let channels = params.channels.as_ref().map_or(2, |c| c.count()).max(1);
        Ok(Self {
            track_id: track.id,
            total_frames: track.num_frames,
            format,
            decoder,
            rate,
            channels,
            pending: Vec::new(),
            pending_pos: 0,
            position: 0,
            eof: false,
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.rate
    }

    pub fn channels(&self) -> usize {
        self.channels
    }

    pub fn total_frames(&self) -> Option<u64> {
        self.total_frames
    }

    pub fn position_frames(&self) -> u64 {
        self.position
    }

    /// Fill `out` with interleaved f32 samples (whole frames).
    /// Returns samples written; 0 means end of track.
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let want = out.len() - out.len() % self.channels;
        let mut written = 0;
        while written < want {
            if self.pending_pos >= self.pending.len() && !self.fill() {
                break;
            }
            let n = (self.pending.len() - self.pending_pos).min(want - written);
            out[written..written + n].copy_from_slice(&self.pending[self.pending_pos..self.pending_pos + n]);
            self.pending_pos += n;
            written += n;
        }
        self.position += (written / self.channels) as u64;
        written
    }

    /// Decode the next packet into `pending`. Returns false at end of stream.
    fn fill(&mut self) -> bool {
        while !self.eof {
            let packet = match self.format.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) => {
                    self.eof = true;
                    break;
                }
                Err(SymError::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(e) => {
                    log::warn!("stopping track after read error: {e}");
                    self.eof = true;
                    break;
                }
            };
            if packet.track_id != self.track_id {
                continue;
            }
            match self.decoder.decode(&packet) {
                Ok(buf) => {
                    // A stream may change channel count mid-file (rare); follow it.
                    self.channels = buf.spec().channels().count().max(1);
                    self.pending.resize(buf.samples_interleaved(), 0.0);
                    buf.copy_to_slice_interleaved(&mut self.pending);
                    self.pending_pos = 0;
                    if !self.pending.is_empty() {
                        return true;
                    }
                }
                // Skip a corrupt packet instead of stopping the track.
                Err(SymError::DecodeError(e)) => log::debug!("skipping bad packet: {e}"),
                Err(e) => {
                    log::warn!("stopping track after decode error: {e}");
                    self.eof = true;
                }
            }
        }
        false
    }

    /// Seek to `seconds` from the start. Returns the actual position in seconds.
    pub fn seek(&mut self, seconds: f64) -> Result<f64, DecodeError> {
        let time = Time::try_from_secs_f64(seconds.max(0.0))
            .ok_or_else(|| DecodeError::Unsupported("bad seek time".into()))?;
        let seeked = self.format.seek(SeekMode::Accurate, SeekTo::Time { time, track_id: Some(self.track_id) })?;
        self.decoder.reset();
        self.pending.clear();
        self.pending_pos = 0;
        self.eof = false;
        // The reader lands on the start of the packet containing the target; decode and
        // discard the frames up to the exact requested time (sample-accurate seek).
        let tb = self.format.tracks().iter().find(|t| t.id == self.track_id).and_then(|t| t.time_base);
        let to_secs = |ts| tb.map(|tb| tb.calc_time_saturating(ts).as_secs_f64());
        let (Some(actual), Some(required)) = (to_secs(seeked.actual_ts), to_secs(seeked.required_ts)) else {
            self.position = (seconds * self.rate as f64).round() as u64;
            return Ok(seconds);
        };
        let mut skip = ((required - actual).max(0.0) * self.rate as f64).round() as usize * self.channels;
        while skip > 0 {
            if self.pending_pos >= self.pending.len() && !self.fill() {
                break;
            }
            let n = (self.pending.len() - self.pending_pos).min(skip);
            self.pending_pos += n;
            skip -= n;
        }
        self.position = (required * self.rate as f64).round() as u64;
        Ok(required)
    }
}
