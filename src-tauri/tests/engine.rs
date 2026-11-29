//! Engine tests with a fake output device that plays 20x faster than real time.

mod common;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::write_sine_segment;
use crossbeam_channel::Receiver;
use resonance_lib::audio::dsp::{GainTags, ReplayGainMode, ReplayGainSettings};
use resonance_lib::audio::engine::{Command, Engine, EngineEvent, PlaybackState};
use resonance_lib::audio::output::{Output, OutputFactory, SampleConsumer, Shared, fill_from_ring};
use resonance_lib::audio::renderer::{OutputFormat, PlayItem, RenderSettings};

const SPEED: u32 = 20;

struct FakeOutput {
    format: OutputFormat,
    stop: Arc<AtomicBool>,
}

impl Output for FakeOutput {
    fn format(&self) -> OutputFormat {
        self.format
    }
    fn description(&self) -> String {
        "fake".into()
    }
}

impl Drop for FakeOutput {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[derive(Clone, Default)]
struct Opened(Arc<Mutex<Vec<(bool, OutputFormat)>>>);

struct FakeFactory {
    opened: Opened,
}

fn spawn(format: OutputFormat, mut ring: SampleConsumer, shared: Arc<Shared>) -> Box<dyn Output> {
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    std::thread::spawn(move || {
        let frames = (format.rate * SPEED / 1000) as usize; // per ms
        let mut buf = vec![0.0f32; frames * format.channels];
        let mut gain = 1.0;
        while !s.load(Ordering::Relaxed) {
            fill_from_ring(&mut buf, format.channels, &mut ring, &shared, &mut gain);
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    Box::new(FakeOutput { format, stop })
}

impl OutputFactory for FakeFactory {
    fn open_shared(
        &mut self,
        _: Option<&str>,
        ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<Box<dyn Output>, String> {
        let f = OutputFormat { rate: 48_000, channels: 2 };
        self.opened.0.lock().unwrap().push((false, f));
        Ok(spawn(f, ring, shared))
    }
    fn open_exclusive(
        &mut self,
        _: Option<&str>,
        format: OutputFormat,
        ring: SampleConsumer,
        shared: Arc<Shared>,
    ) -> Result<Box<dyn Output>, String> {
        self.opened.0.lock().unwrap().push((true, format));
        Ok(spawn(format, ring, shared))
    }
}

fn settings() -> RenderSettings {
    RenderSettings {
        replaygain: ReplayGainSettings { mode: ReplayGainMode::Off, ..Default::default() },
        ..Default::default()
    }
}

fn item(id: u64, path: &Path) -> PlayItem {
    PlayItem {
        entry_id: id,
        track_id: id as i64,
        path: path.into(),
        gain: GainTags::default(),
        album: None,
        track_no: None,
        remote: None,
    }
}

fn start(s: RenderSettings) -> (Engine, Receiver<EngineEvent>, Opened) {
    let (tx, rx) = crossbeam_channel::unbounded();
    let opened = Opened::default();
    let engine = Engine::start(Box::new(FakeFactory { opened: opened.clone() }), tx, s, 1.0);
    (engine, rx, opened)
}

/// Collect events until `stop` returns true (or time out).
fn collect_until(
    rx: &Receiver<EngineEvent>,
    secs: u64,
    mut stop: impl FnMut(&EngineEvent) -> bool,
) -> Vec<EngineEvent> {
    let deadline = Instant::now() + Duration::from_secs(secs);
    let mut v = vec![];
    while let Ok(e) = rx.recv_deadline(deadline) {
        let done = stop(&e);
        v.push(e);
        if done {
            break;
        }
    }
    v
}

#[test]
fn plays_a_queue_through_to_the_end_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a.wav"), dir.path().join("b.wav"));
    write_sine_segment(&a, 0, 48_000, 440.0, 48_000);
    write_sine_segment(&b, 48_000, 48_000, 440.0, 48_000);
    let (engine, rx, _) = start(settings());
    engine.send(Command::Play(item(1, &a), 0.0));
    engine.send(Command::SetNext(Some(item(2, &b))));

    let events = collect_until(&rx, 10, |e| *e == EngineEvent::EndOfQueue);
    let starts: Vec<_> = events
        .iter()
        .filter_map(|e| if let EngineEvent::TrackStarted { entry_id } = e { Some(*entry_id) } else { None })
        .collect();
    assert_eq!(starts, [1, 2]);
    assert!(events.contains(&EngineEvent::State { state: PlaybackState::Playing }));
    assert!(events.contains(&EngineEvent::State { state: PlaybackState::Stopped }));
    // Positions only move forward within a track.
    let pos_b: Vec<f64> = events
        .iter()
        .filter_map(|e| if let EngineEvent::Position { entry_id: 2, secs } = e { Some(*secs) } else { None })
        .collect();
    assert!(pos_b.windows(2).all(|w| w[1] >= w[0]), "{pos_b:?}");
}

#[test]
fn pause_freezes_position_and_seek_jumps() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.wav");
    write_sine_segment(&a, 0, 48_000 * 20, 440.0, 48_000); // 20 s (1 s at test speed)
    let (engine, rx, _) = start(settings());
    engine.send(Command::Play(item(1, &a), 0.0));
    collect_until(&rx, 5, |e| matches!(e, EngineEvent::Position { secs, .. } if *secs > 2.0));

    engine.send(Command::Pause);
    collect_until(&rx, 2, |e| *e == EngineEvent::State { state: PlaybackState::Paused });
    std::thread::sleep(Duration::from_millis(300));
    let during_pause = collect_until(&rx, 1, |_| false);
    assert!(!during_pause.iter().any(|e| matches!(e, EngineEvent::Position { .. })), "no progress while paused");

    engine.send(Command::Seek(15.0));
    engine.send(Command::Resume);
    let ev = collect_until(&rx, 5, |e| matches!(e, EngineEvent::Position { .. }));
    let Some(EngineEvent::Position { secs, .. }) = ev.last() else { panic!("no position: {ev:?}") };
    assert!((15.0..16.0).contains(secs), "after seek: {secs}");
}

#[test]
fn bit_perfect_reopens_the_device_at_each_files_format() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a.wav"), dir.path().join("b.wav"));
    write_sine_segment(&a, 0, 44_100 / 2, 440.0, 44_100);
    write_sine_segment(&b, 0, 96_000 / 2, 440.0, 96_000);
    let s = RenderSettings { bit_perfect: true, ..settings() };
    let (engine, rx, opened) = start(s);
    engine.send(Command::Play(item(1, &a), 0.0));
    engine.send(Command::SetNext(Some(item(2, &b))));
    let events = collect_until(&rx, 10, |e| *e == EngineEvent::EndOfQueue);
    assert!(events.contains(&EngineEvent::EndOfQueue), "{events:?}");

    let formats: Vec<_> = opened.0.lock().unwrap().iter().filter(|(ex, _)| *ex).map(|(_, f)| f.rate).collect();
    assert!(formats.ends_with(&[44_100, 96_000]), "exclusive formats opened: {formats:?}");
}

/// Plays ~1 s of a quiet tone through the real default device (shared mode).
/// Run explicitly: `cargo test --test engine real_device -- --ignored`
#[test]
#[ignore = "uses the real sound card"]
fn real_device_smoke() {
    use resonance_lib::audio::output::SystemOutputs;
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.wav");
    write_sine_segment(&a, 0, 44_100, 440.0, 44_100);
    let (tx, rx) = crossbeam_channel::unbounded();
    let engine = Engine::start(Box::new(SystemOutputs), tx, settings(), 0.2);
    engine.send(Command::Play(item(1, &a), 0.0));
    let events =
        collect_until(&rx, 5, |e| *e == EngineEvent::EndOfQueue || matches!(e, EngineEvent::OutputError { .. }));
    println!("{events:#?}");
    assert!(events.iter().any(|e| matches!(e, EngineEvent::Output { .. })), "device opened");
    assert!(events.contains(&EngineEvent::EndOfQueue), "played to the end");
}

#[test]
fn suspend_releases_the_device_and_resume_continues_where_it_left_off() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.wav");
    write_sine_segment(&a, 0, 48_000 * 20, 440.0, 48_000); // 20 s (1 s at test speed)
    let (engine, rx, opened) = start(settings());
    engine.send(Command::Play(item(1, &a), 0.0));
    collect_until(&rx, 5, |e| matches!(e, EngineEvent::Position { secs, .. } if *secs > 4.0));
    let opens_before = opened.0.lock().unwrap().len();

    engine.send(Command::Suspend);
    collect_until(&rx, 2, |e| *e == EngineEvent::State { state: PlaybackState::Paused });
    engine.send(Command::Resume);
    let ev = collect_until(&rx, 5, |e| matches!(e, EngineEvent::Position { .. }));
    assert_eq!(opened.0.lock().unwrap().len(), opens_before + 1, "device was released and reopened");
    let Some(EngineEvent::Position { secs, .. }) = ev.last() else { panic!("no position: {ev:?}") };
    assert!((4.0..8.0).contains(secs), "resumed near where it stopped, got {secs}");
}
