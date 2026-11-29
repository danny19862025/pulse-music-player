//! Offline tests of the playback pipeline on generated audio.

mod common;

use std::path::{Path, PathBuf};

use common::{Fixture, write_sine_segment, write_tagged};
use resonance_lib::audio::dsp::{GainTags, ReplayGainMode, ReplayGainSettings};
use resonance_lib::audio::renderer::{OutputFormat, PlayItem, RenderEvent, RenderSettings, Renderer};

const STEREO_44: OutputFormat = OutputFormat { rate: 44_100, channels: 2 };
const STEREO_48: OutputFormat = OutputFormat { rate: 48_000, channels: 2 };

fn item(id: u64, path: &Path) -> PlayItem {
    PlayItem {
        entry_id: id,
        track_id: id as i64,
        path: path.to_path_buf(),
        gain: GainTags::default(),
        album: None,
        track_no: None,
        remote: None,
    }
}

fn plain() -> RenderSettings {
    RenderSettings {
        replaygain: ReplayGainSettings { mode: ReplayGainMode::Off, ..Default::default() },
        ..Default::default()
    }
}

/// Render everything: `items` played in order. Returns (samples, events).
fn render_all(fmt: OutputFormat, settings: RenderSettings, items: Vec<PlayItem>) -> (Vec<f32>, Vec<RenderEvent>) {
    let mut r = Renderer::new(fmt, settings);
    let mut queue = items.into_iter();
    r.set_next(queue.next());
    let mut out = Vec::new();
    let mut events = Vec::new();
    for _ in 0..100_000 {
        let n = r.render(&mut out, 1024);
        for e in r.take_events() {
            if let RenderEvent::Started { .. } | RenderEvent::Failed { .. } = e {
                r.set_next(queue.next()); // like the player: queue the following item on each start
            }
            let end = e == RenderEvent::EndOfQueue;
            events.push(e);
            if end {
                return (out, events);
            }
        }
        if n == 0 && r.is_idle() {
            break;
        }
    }
    (out, events)
}

fn started_frames(events: &[RenderEvent]) -> Vec<(u64, u64)> {
    events
        .iter()
        .filter_map(|e| match e {
            RenderEvent::Started { entry_id, at_frame, .. } => Some((*entry_id, *at_frame)),
            _ => None,
        })
        .collect()
}

/// Largest sample-to-sample jump on the left channel within `range` (frames).
fn max_jump(samples: &[f32], range: std::ops::Range<usize>) -> f32 {
    let left: Vec<f32> = samples.chunks(2).map(|f| f[0]).collect();
    left[range.start.max(1)..range.end.min(left.len())]
        .iter()
        .zip(&left[range.start.max(1) - 1..])
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max)
}

fn two_halves(dir: &Path, rate: u32, frames: u32) -> (PathBuf, PathBuf) {
    let (a, b) = (dir.join("a.wav"), dir.join("b.wav"));
    write_sine_segment(&a, 0, frames, 440.0, rate);
    write_sine_segment(&b, frames, frames, 440.0, rate);
    (a, b)
}

#[test]
fn gapless_join_at_native_rate_is_sample_exact() {
    let dir = tempfile::tempdir().unwrap();
    let n = 22_050;
    let (a, b) = two_halves(dir.path(), 44_100, n);
    let (out, events) = render_all(STEREO_44, plain(), vec![item(1, &a), item(2, &b)]);

    assert_eq!(out.len(), 2 * n as usize * 2, "no samples lost or added");
    assert_eq!(started_frames(&events), [(1, 0), (2, n as u64)]);
    // The join must be as smooth as the rest of the wave (no click).
    let normal = max_jump(&out, 100..10_000);
    let at_join = max_jump(&out, n as usize - 50..n as usize + 50);
    assert!(at_join <= normal * 1.01, "join jump {at_join} vs normal {normal}");
}

#[test]
fn gapless_join_survives_resampling() {
    let dir = tempfile::tempdir().unwrap();
    let n = 22_050;
    let (a, b) = two_halves(dir.path(), 44_100, n);
    let (out, _) = render_all(STEREO_48, plain(), vec![item(1, &a), item(2, &b)]);

    let expected = (2 * n) as f64 * 48_000.0 / 44_100.0;
    let frames = out.len() / 2;
    assert!((frames as f64 - expected).abs() < 1_500.0, "{frames} vs {expected}");
    let join = (n as f64 * 48_000.0 / 44_100.0) as usize;
    let normal = max_jump(&out, 2_000..10_000);
    let at_join = max_jump(&out, join - 200..join + 200);
    assert!(at_join <= normal * 1.05, "join jump {at_join} vs normal {normal}");
}

#[test]
fn rate_change_between_tracks_keeps_the_resampler_tail() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a.wav"), dir.path().join("b.wav"));
    write_sine_segment(&a, 0, 44_100, 440.0, 44_100); // 1 s, needs resampling
    write_sine_segment(&b, 0, 48_000, 440.0, 48_000); // 1 s, native
    let (out, _) = render_all(STEREO_48, plain(), vec![item(1, &a), item(2, &b)]);
    let frames = out.len() / 2;
    assert!((frames as i64 - 96_000).abs() < 1_500, "got {frames} frames, expected ~96000");
}

#[test]
fn crossfade_overlaps_tracks_from_different_albums() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = two_halves(dir.path(), 44_100, 44_100);
    let mut s = plain();
    s.crossfade_secs = 0.5;
    let (out, events) = render_all(STEREO_44, s, vec![item(1, &a), item(2, &b)]);

    let frames = out.len() / 2;
    assert!((frames as i64 - 66_150).abs() < 1_024, "1 s + 1 s - 0.5 s overlap, got {frames}");
    let starts = started_frames(&events);
    assert!((starts[1].1 as i64 - 22_050).abs() < 1_024, "B starts at the fade: {starts:?}");
}

#[test]
fn consecutive_album_tracks_are_never_crossfaded() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = two_halves(dir.path(), 44_100, 44_100);
    let mut s = plain();
    s.crossfade_secs = 0.5;
    let mut ia = item(1, &a);
    let mut ib = item(2, &b);
    (ia.album, ia.track_no) = (Some("Album".into()), Some(1));
    (ib.album, ib.track_no) = (Some("Album".into()), Some(2));
    let (out, _) = render_all(STEREO_44, s, vec![ia, ib]);
    assert_eq!(out.len() / 2, 88_200);
}

#[test]
fn bit_perfect_output_is_untouched_and_follows_the_file_format() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.wav");
    write_sine_segment(&a, 0, 4_800, 440.0, 48_000);
    let s = RenderSettings { bit_perfect: true, ..RenderSettings::default() }; // RG on: must be ignored

    let mut r = Renderer::new(STEREO_44, s);
    r.set_next(Some(item(1, &a)));
    let mut out = vec![];
    assert_eq!(r.render(&mut out, 1024), 0, "waits for the device to switch format");
    assert!(r.take_events().contains(&RenderEvent::FormatChange(STEREO_48)));

    r.set_output_format(STEREO_48);
    while r.render(&mut out, 1024) > 0 {}
    let reader = hound::WavReader::open(&a).unwrap();
    let original: Vec<f32> = reader.into_samples::<i16>().map(|s| s.unwrap() as f32 / 32_768.0).collect();
    assert_eq!(out, original, "every sample identical");
}

#[test]
fn replaygain_scales_the_signal() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.wav");
    write_sine_segment(&a, 0, 44_100, 440.0, 44_100);
    let mut it = item(1, &a);
    it.gain = GainTags { track_gain: Some(-6.0206), ..Default::default() };
    let s = RenderSettings {
        replaygain: ReplayGainSettings { mode: ReplayGainMode::Track, ..Default::default() },
        ..plain()
    };
    let (out, _) = render_all(STEREO_44, s, vec![it]);
    let peak = out.iter().fold(0f32, |m, v| m.max(v.abs()));
    assert!((peak - 0.25).abs() < 0.01, "0.5 peak halved to {peak}");
}

#[test]
fn seek_jumps_within_the_track() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.wav");
    write_sine_segment(&a, 0, 44_100, 440.0, 44_100);
    let mut r = Renderer::new(STEREO_44, plain());
    r.play_now(item(1, &a), 0.0);
    let mut out = vec![];
    r.render(&mut out, 1024);
    let pos = r.seek(0.75).unwrap();
    assert!((pos - 0.75).abs() < 0.01, "seeked to {pos}");
    out.clear();
    while r.render(&mut out, 1024) > 0 {}
    assert!((out.len() as i64 / 2 - 11_025).abs() < 64, "0.25 s left, got {}", out.len() / 2);
}

#[test]
fn unplayable_items_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("bad.flac");
    std::fs::write(&bad, b"nope").unwrap();
    let good = dir.path().join("good.wav");
    write_tagged(&good, &Fixture { seconds: 0.1, ..Default::default() });
    let (out, events) = render_all(STEREO_44, plain(), vec![item(1, &bad), item(2, &good)]);
    assert!(events.iter().any(|e| matches!(e, RenderEvent::Failed { entry_id: 1, .. })));
    assert_eq!(started_frames(&events), [(2, 0)]);
    assert!(!out.is_empty());
}

#[test]
fn streams_remote_tracks_gaplessly_with_auth_headers() {
    use resonance_lib::audio::http_stream::RemoteSpec;
    let dir = tempfile::tempdir().unwrap();
    let n = 22_050;
    let (a, b) = two_halves(dir.path(), 44_100, n);
    let mut server = mockito::Server::new();
    let ma = server
        .mock("GET", "/a")
        .match_header("authorization", "MediaBrowser Token=\"secret\"")
        .with_body(std::fs::read(&a).unwrap())
        .create();
    let mb = server
        .mock("GET", "/b")
        .match_header("authorization", "MediaBrowser Token=\"secret\"")
        .with_body(std::fs::read(&b).unwrap())
        .create();
    let remote = |id: u64, p: &str| {
        let mut it = item(id, Path::new("unused"));
        it.remote = Some(RemoteSpec {
            url: format!("{}{p}", server.url()),
            headers: vec![("Authorization".into(), "MediaBrowser Token=\"secret\"".into())],
            ext: Some("wav".into()),
        });
        it
    };
    let (out, events) = render_all(STEREO_44, plain(), vec![remote(1, "/a"), remote(2, "/b")]);
    ma.assert();
    mb.assert();
    assert_eq!(out.len(), 2 * n as usize * 2, "every sample arrived");
    assert_eq!(started_frames(&events), [(1, 0), (2, n as u64)]);
    let normal = max_jump(&out, 100..10_000);
    let at_join = max_jump(&out, n as usize - 50..n as usize + 50);
    assert!(at_join <= normal * 1.01, "remote join is seamless: {at_join} vs {normal}");
}

#[test]
fn unreachable_remote_track_is_skipped_with_a_reason() {
    use resonance_lib::audio::http_stream::RemoteSpec;
    let mut server = mockito::Server::new();
    server.mock("GET", "/gone").with_status(404).create();
    let mut it = item(7, Path::new("unused"));
    it.remote = Some(RemoteSpec { url: format!("{}/gone", server.url()), headers: vec![], ext: None });
    let (_, events) = render_all(STEREO_44, plain(), vec![it]);
    let failed = events.iter().find_map(|e| match e {
        RenderEvent::Failed { entry_id: 7, error } => Some(error.clone()),
        _ => None,
    });
    assert!(failed.is_some_and(|e| e.contains("404")), "{events:?}");
}
