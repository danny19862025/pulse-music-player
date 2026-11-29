//! Reads metadata from audio files with `lofty`.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::PictureType;
use lofty::tag::{ItemKey, Tag};

use super::model::TrackMeta;

/// File extensions the library picks up (lower-case, no dot).
pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "ogg", "oga", "opus", "m4a", "mp4", "aac", "alac", "wav", "wv", "ape", "aif",
    "aiff", "mpc",
];

pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// What `read` found, plus the cover image bytes so the caller can cache them.
pub struct ReadResult {
    pub meta: TrackMeta,
    pub cover: Option<Vec<u8>>,
}

#[derive(Debug, thiserror::Error)]
pub enum TagError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("unreadable audio file: {0}")]
    Parse(String),
}

pub fn read(path: &Path) -> Result<ReadResult, TagError> {
    let fs_meta = fs::metadata(path)?;
    let mtime = fs_meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64);

    let tagged = lofty::read_from_path(path).map_err(|e| TagError::Parse(e.to_string()))?;
    let props = tagged.properties();
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    let s = |k: ItemKey| tag.and_then(|t| t.get_string(k)).map(str::trim).filter(|v| !v.is_empty());
    let file_stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    let artist = s(ItemKey::TrackArtist).unwrap_or("Unknown Artist").to_string();
    let album_artist = s(ItemKey::AlbumArtist).map(str::to_string).unwrap_or_else(|| artist.clone());

    let meta = TrackMeta {
        path: path.to_string_lossy().into_owned(),
        title: s(ItemKey::TrackTitle).map(str::to_string).unwrap_or(file_stem),
        artist,
        album_artist,
        album: s(ItemKey::AlbumTitle).unwrap_or("Unknown Album").to_string(),
        genre: s(ItemKey::Genre).map(str::to_string),
        year: s(ItemKey::Year).or_else(|| s(ItemKey::RecordingDate)).and_then(parse_year),
        track_no: s(ItemKey::TrackNumber).and_then(parse_index),
        disc_no: s(ItemKey::DiscNumber).and_then(parse_index),
        duration_ms: props.duration().as_millis() as u64,
        sample_rate: props.sample_rate(),
        bit_depth: props.bit_depth(),
        channels: props.channels(),
        codec: codec_name(path),
        rg_track_gain: s(ItemKey::ReplayGainTrackGain).and_then(parse_gain),
        rg_track_peak: s(ItemKey::ReplayGainTrackPeak).and_then(parse_gain),
        rg_album_gain: s(ItemKey::ReplayGainAlbumGain).and_then(parse_gain),
        rg_album_peak: s(ItemKey::ReplayGainAlbumPeak).and_then(parse_gain),
        artwork: None,
        mtime,
        size: fs_meta.len(),
    };

    Ok(ReadResult { meta, cover: tag.and_then(front_cover) })
}

fn front_cover(tag: &Tag) -> Option<Vec<u8>> {
    let pics = tag.pictures();
    pics.iter()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pics.first())
        .map(|p| p.data().to_vec())
}

fn codec_name(path: &Path) -> String {
    match path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("mp3") => "MP3",
        Some("flac") => "FLAC",
        Some("ogg" | "oga") => "Vorbis",
        Some("opus") => "Opus",
        Some("m4a" | "mp4" | "aac" | "alac") => "AAC/ALAC",
        Some("wav") => "WAV",
        Some("wv") => "WavPack",
        Some("ape") => "APE",
        Some("aif" | "aiff") => "AIFF",
        Some("mpc") => "Musepack",
        _ => "Unknown",
    }
    .to_string()
}

/// "3/12" → 3, "07" → 7, "0" → None.
pub fn parse_index(v: &str) -> Option<u32> {
    v.split('/').next()?.trim().parse().ok().filter(|n| *n > 0)
}

/// "2019-04-02" / "2019" → 2019.
pub fn parse_year(v: &str) -> Option<i32> {
    let digits: String = v.chars().take_while(char::is_ascii_digit).collect();
    if digits.len() == 4 { digits.parse().ok() } else { None }
}

/// "-6.54 dB" / "0.988" → number.
pub fn parse_gain(v: &str) -> Option<f32> {
    let cleaned = v.trim().trim_end_matches(|c: char| c.is_alphabetic() || c.is_whitespace());
    cleaned.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_track_and_disc_numbers() {
        assert_eq!(parse_index("3/12"), Some(3));
        assert_eq!(parse_index("07"), Some(7));
        assert_eq!(parse_index("0"), None);
        assert_eq!(parse_index("x"), None);
    }

    #[test]
    fn parses_years_from_dates() {
        assert_eq!(parse_year("2019-04-02"), Some(2019));
        assert_eq!(parse_year("1999"), Some(1999));
        assert_eq!(parse_year("99"), None);
    }

    #[test]
    fn parses_replaygain_values() {
        assert_eq!(parse_gain("-6.54 dB"), Some(-6.54));
        assert_eq!(parse_gain("+1.20 dB"), Some(1.2));
        assert_eq!(parse_gain("0.988123"), Some(0.988123));
        assert_eq!(parse_gain("garbage"), None);
    }

    #[test]
    fn recognises_audio_extensions_case_insensitively() {
        assert!(is_audio_file(Path::new("a/B.FLAC")));
        assert!(is_audio_file(Path::new("x.opus")));
        assert!(!is_audio_file(Path::new("cover.jpg")));
        assert!(!is_audio_file(Path::new("noext")));
    }
}
