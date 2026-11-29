//! Test fixtures: generated audio files. No copyrighted music is used.
#![allow(dead_code)]

use std::path::Path;

use lofty::config::WriteOptions;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{ItemKey, Tag, TagExt, TagType};

pub struct Fixture<'a> {
    pub title: &'a str,
    pub artist: &'a str,
    pub album: &'a str,
    pub track: u32,
    pub seconds: f32,
    pub freq: f32,
    pub sample_rate: u32,
    pub rg_track_gain: Option<&'a str>,
    pub cover: Option<&'a [u8]>,
}

impl Default for Fixture<'_> {
    fn default() -> Self {
        Self {
            title: "Test Tone",
            artist: "Fixture Band",
            album: "Fixture Album",
            track: 1,
            seconds: 0.5,
            freq: 440.0,
            sample_rate: 44_100,
            rg_track_gain: None,
            cover: None,
        }
    }
}

/// Write frames `start..start+frames` of one continuous 16-bit stereo sine wave.
/// Two files written with consecutive ranges join with no phase jump.
pub fn write_sine_segment(path: &Path, start: u32, frames: u32, freq: f32, sample_rate: u32) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let spec = hound::WavSpec { channels: 2, sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in start..start + frames {
        let v = (i as f64 / sample_rate as f64 * freq as f64 * std::f64::consts::TAU).sin();
        let s = (v * 0.5 * i16::MAX as f64) as i16;
        w.write_sample(s).unwrap();
        w.write_sample(s).unwrap();
    }
    w.finalize().unwrap();
}

/// Write a 16-bit stereo sine-wave WAV.
pub fn write_sine_wav(path: &Path, seconds: f32, freq: f32, sample_rate: u32) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    let frames = (seconds * sample_rate as f32) as u32;
    for i in 0..frames {
        let v = (i as f32 / sample_rate as f32 * freq * std::f32::consts::TAU).sin();
        let s = (v * 0.5 * i16::MAX as f32) as i16;
        w.write_sample(s).unwrap();
        w.write_sample(s).unwrap();
    }
    w.finalize().unwrap();
}

/// Write a tagged WAV (ID3v2 chunk) described by `f`.
pub fn write_tagged(path: &Path, f: &Fixture) {
    write_sine_wav(path, f.seconds, f.freq, f.sample_rate);
    let mut tag = Tag::new(TagType::Id3v2);
    tag.insert_text(ItemKey::TrackTitle, f.title.into());
    tag.insert_text(ItemKey::TrackArtist, f.artist.into());
    tag.insert_text(ItemKey::AlbumArtist, f.artist.into());
    tag.insert_text(ItemKey::AlbumTitle, f.album.into());
    tag.insert_text(ItemKey::TrackNumber, f.track.to_string());
    tag.insert_text(ItemKey::RecordingDate, "2024-03-01".into());
    if let Some(g) = f.rg_track_gain {
        tag.insert_text(ItemKey::ReplayGainTrackGain, g.into());
    }
    if let Some(img) = f.cover {
        tag.push_picture(
            Picture::unchecked(img.to_vec())
                .pic_type(PictureType::CoverFront)
                .mime_type(MimeType::Png)
                .build(),
        );
    }
    tag.save_to_path(path, WriteOptions::default()).unwrap();
}

/// A tiny valid PNG header (enough for format sniffing + hashing).
pub const FAKE_PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
