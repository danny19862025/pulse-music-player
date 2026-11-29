//! The playback engine thread: owns the renderer and the output, takes
//! commands, keeps the ring buffer topped up and reports what is *audible*
//! (not merely decoded) through events.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender};
use serde::Serialize;

use super::output::{Output, OutputFactory, Shared};
use super::renderer::{OutputFormat, PlayItem, RenderEvent, RenderSettings, Renderer};

/// Audio kept buffered ahead of the device.
const BUFFER_SECS: f32 = 0.25;
const RENDER_FRAMES: usize = 1024;
const POSITION_EVERY: Duration = Duration::from_millis(200);

#[derive(Debug, Clone)]
pub enum Command {
    /// Start `item` now at `offset` seconds (drops anything playing).
    Play(PlayItem, f64),
    /// What follows the current item (None = stop after it).
    SetNext(Option<PlayItem>),
    Pause,
    /// Pause and release the audio device (so another source can use it in exclusive mode).
    /// Resume reopens it and continues from the same position.
    Suspend,
    Resume,
    Stop,
    Seek(f64),
    SetVolume(f32),
    SetSettings(RenderSettings),
    /// Output device id (None = system default).
    SetDevice(Option<String>),
    Shutdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EngineEvent {
    /// `entry_id` is now audible.
    #[serde(rename_all = "camelCase")]
    TrackStarted {
        entry_id: u64,
    },
    #[serde(rename_all = "camelCase")]
    Position {
        entry_id: u64,
        secs: f64,
    },
    State {
        state: PlaybackState,
    },
    /// The last queued item finished playing.
    EndOfQueue,
    #[serde(rename_all = "camelCase")]
    TrackFailed {
        entry_id: u64,
        error: String,
    },
    #[serde(rename_all = "camelCase")]
    Output {
        description: String,
        format: OutputFormat,
        exclusive: bool,
    },
    OutputError {
        message: String,
    },
}

pub struct Engine {
    tx: Sender<Command>,
    thread: Option<JoinHandle<()>>,
}

impl Engine {
    pub fn start(
        factory: Box<dyn OutputFactory>,
        events: Sender<EngineEvent>,
        settings: RenderSettings,
        volume: f32,
    ) -> Self {
        let (tx, rx) = crossbeam_channel::unbounded();
        let thread = std::thread::Builder::new()
            .name("audio-engine".into())
            .spawn(move || Worker::new(factory, events, settings, volume).run(rx))
            .expect("spawn audio engine");
        Self { tx, thread: Some(thread) }
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.tx.send(cmd);
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Shutdown);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// A track start that has been rendered but not yet heard.
struct Marker {
    at_frame: u64,
    entry_id: u64,
    offset_secs: f64,
}

struct Worker {
    factory: Box<dyn OutputFactory>,
    events: Sender<EngineEvent>,
    shared: Arc<Shared>,
    output: Option<Box<dyn Output>>,
    ring: Option<rtrb::Producer<f32>>,
    renderer: Renderer,
    device: Option<String>,
    state: PlaybackState,
    markers: VecDeque<Marker>,
    /// The marker currently audible.
    audible: Option<Marker>,
    /// Frame at which rendering ran out (end of queue), if it has.
    end_at: Option<u64>,
    /// Bit-perfect format waiting for the ring to drain before reopening the device.
    pending_format: Option<OutputFormat>,
    last_position: Instant,
    scratch: Vec<f32>,
    retry_output_at: Option<Instant>,
    /// Position to resume at after a Suspend released the device.
    suspended_at: Option<f64>,
}

impl Worker {
    fn new(
        factory: Box<dyn OutputFactory>,
        events: Sender<EngineEvent>,
        settings: RenderSettings,
        volume: f32,
    ) -> Self {
        let shared = Shared::new();
        shared.set_volume(volume);
        Self {
            factory,
            events,
            shared,
            output: None,
            ring: None,
            renderer: Renderer::new(OutputFormat { rate: 48_000, channels: 2 }, settings),
            device: None,
            state: PlaybackState::Stopped,
            markers: VecDeque::new(),
            audible: None,
            end_at: None,
            pending_format: None,
            last_position: Instant::now(),
            scratch: Vec::new(),
            retry_output_at: None,
            suspended_at: None,
        }
    }

    fn emit(&self, e: EngineEvent) {
        let _ = self.events.send(e);
    }

    fn run(mut self, rx: Receiver<Command>) {
        loop {
            // Sleep briefly when there is nothing to do; wake immediately on a command.
            let wait =
                if self.state == PlaybackState::Playing { Duration::from_millis(5) } else { Duration::from_millis(50) };
            match rx.recv_timeout(wait) {
                Ok(Command::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(cmd) => {
                    self.handle(cmd);
                    while let Ok(cmd) = rx.try_recv() {
                        if matches!(cmd, Command::Shutdown) {
                            return;
                        }
                        self.handle(cmd);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.tick();
        }
        self.output = None;
    }

    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Play(item, offset) => {
                if self.output.is_none() && !self.open_output(None) {
                    self.emit(EngineEvent::TrackFailed {
                        entry_id: item.entry_id,
                        error: "no audio output available".into(),
                    });
                    return;
                }
                self.suspended_at = None;
                self.flush();
                self.renderer.play_now(item, offset);
                self.set_state(PlaybackState::Playing);
                self.tick();
            }
            Command::SetNext(item) => self.renderer.set_next(item),
            Command::Pause if self.state == PlaybackState::Playing => self.set_state(PlaybackState::Paused),
            Command::Resume if self.state == PlaybackState::Paused => {
                if self.output.is_none() {
                    // Suspended: reopen the device and pick up where we left off.
                    let pos = self.suspended_at.take();
                    if !self.open_output(None) {
                        return;
                    }
                    if let Some(secs) = pos {
                        self.renderer.seek(secs);
                    }
                }
                self.set_state(PlaybackState::Playing);
            }
            Command::Suspend => {
                if self.state == PlaybackState::Playing {
                    self.set_state(PlaybackState::Paused);
                }
                if self.output.is_some() && self.state != PlaybackState::Stopped {
                    self.suspended_at = self.audible_position().map(|(_, s)| s);
                    self.markers.clear();
                    self.end_at = None;
                    self.output = None; // releases the device
                    self.ring = None;
                }
            }
            Command::Pause | Command::Resume => {}
            Command::Stop => {
                self.flush();
                self.renderer.stop();
                self.audible = None;
                self.set_state(PlaybackState::Stopped);
            }
            Command::Seek(secs) => {
                if self.audible.is_some() {
                    self.flush();
                    self.renderer.seek(secs);
                    self.tick();
                }
            }
            Command::SetVolume(v) => self.shared.set_volume(v),
            Command::SetSettings(s) => {
                let mode_changed = s.bit_perfect != self.renderer.settings().bit_perfect;
                self.renderer.set_settings(s);
                if mode_changed {
                    self.reopen_keeping_position();
                }
            }
            Command::SetDevice(d) => {
                self.device = d;
                self.reopen_keeping_position();
            }
            Command::Shutdown => {}
        }
    }

    fn set_state(&mut self, s: PlaybackState) {
        self.shared.paused.store(s != PlaybackState::Playing, Ordering::Relaxed);
        if s != self.state {
            self.state = s;
            self.emit(EngineEvent::State { state: s });
        }
    }

    /// Frames the device has played, in the renderer's frame clock.
    fn played(&self) -> u64 {
        self.shared.played_frames.load(Ordering::Relaxed)
    }

    /// Discard buffered audio and restart the frame clock at what has been played.
    fn flush(&mut self) {
        if self.output.is_some() {
            self.shared.flush.store(true, Ordering::Release);
            // The callback clears the flag after draining; wait at most a few periods.
            let deadline = Instant::now() + Duration::from_millis(250);
            // (The callback drains on flush even while paused.)
            while self.shared.flush.load(Ordering::Acquire) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(1));
            }
            if self.shared.flush.load(Ordering::Acquire) {
                // Stalled device: drain by recreating the ring.
                self.shared.flush.store(false, Ordering::Release);
                self.reopen_output_raw();
            }
        }
        self.markers.clear();
        self.end_at = None;
        self.renderer.reset_frame_clock(self.played());
    }

    fn open_output(&mut self, exclusive_format: Option<OutputFormat>) -> bool {
        self.output = None; // release the device first
        let cap = (BUFFER_SECS * 192_000.0) as usize * 8;
        let (producer, consumer) = rtrb::RingBuffer::new(cap);
        self.shared.played_frames.store(0, Ordering::Relaxed);
        self.shared.failed.store(false, Ordering::Relaxed);
        let want_exclusive = self.renderer.settings().bit_perfect;
        let result = if want_exclusive {
            let fmt = exclusive_format.unwrap_or(self.renderer.format());
            self.factory.open_exclusive(self.device.as_deref(), fmt, consumer, self.shared.clone())
        } else {
            self.factory.open_shared(self.device.as_deref(), consumer, self.shared.clone())
        };
        match result {
            Ok(out) => {
                let format = out.format();
                self.emit(EngineEvent::Output { description: out.description(), format, exclusive: want_exclusive });
                if format != self.renderer.format() {
                    self.renderer.set_output_format(format);
                }
                self.renderer.reset_frame_clock(0);
                self.output = Some(out);
                self.ring = Some(producer);
                self.retry_output_at = None;
                true
            }
            Err(message) => {
                self.emit(EngineEvent::OutputError { message });
                self.ring = None;
                false
            }
        }
    }

    /// Reopen the same output (fresh ring), without touching the renderer position.
    fn reopen_output_raw(&mut self) {
        let fmt = self.output.as_ref().map(|o| o.format());
        self.open_output(fmt);
    }

    /// Reopen the device (new device / mode) and resume from the audible position.
    fn reopen_keeping_position(&mut self) {
        let pos = self.audible_position();
        let had_output = self.output.is_some();
        self.markers.clear();
        self.end_at = None;
        if !had_output && self.state == PlaybackState::Stopped {
            return; // opens lazily on next Play
        }
        self.open_output(None);
        if let (Some((_, secs)), true) = (pos, self.output.is_some()) {
            self.renderer.seek(secs);
        }
    }

    fn audible_position(&self) -> Option<(u64, f64)> {
        let m = self.audible.as_ref()?;
        let rate = self.renderer.format().rate as f64;
        let secs = m.offset_secs + self.played().saturating_sub(m.at_frame) as f64 / rate;
        Some((m.entry_id, secs))
    }

    fn tick(&mut self) {
        // Device failure (unplugged etc.): retry once a second, resuming where we were.
        if self.shared.failed.load(Ordering::Relaxed) && self.output.is_some() {
            self.emit(EngineEvent::OutputError { message: "audio device stopped; reconnecting…".into() });
            self.output = None;
            self.retry_output_at = Some(Instant::now());
        }
        if self.output.is_none() && self.state != PlaybackState::Stopped {
            if self.retry_output_at.is_some_and(|t| t <= Instant::now()) {
                self.reopen_keeping_position();
                if self.output.is_none() {
                    self.retry_output_at = Some(Instant::now() + Duration::from_secs(1));
                }
            }
            return;
        }

        if self.state != PlaybackState::Stopped {
            self.fill_ring();
        }
        self.update_audible();
    }

    fn fill_ring(&mut self) {
        let Some(ring) = &self.ring else { return };
        let fmt = self.renderer.format();
        let target = (BUFFER_SECS * fmt.rate as f32) as usize * fmt.channels;
        let buffered = ring.buffer().capacity() - ring.slots();
        if buffered >= target || self.pending_format.is_some() {
            self.check_pending_format();
            return;
        }
        let mut budget = (target - buffered) / fmt.channels;
        while budget > 0 {
            self.scratch.clear();
            let n = self.renderer.render(&mut self.scratch, budget.min(RENDER_FRAMES));
            if n > 0 {
                let ring = self.ring.as_mut().expect("ring");
                let (_, rest) = ring.push_partial_slice(&self.scratch);
                debug_assert!(rest.is_empty(), "ring sized for target buffer");
            }
            self.process_render_events();
            if n == 0 {
                break;
            }
            budget = budget.saturating_sub(n);
        }
        // Everything requested failed to open: finish instead of "playing" silence forever.
        if self.renderer.is_idle() && self.end_at.is_none() && self.state == PlaybackState::Playing {
            self.end_at = Some(self.renderer.frames_out());
        }
        self.check_pending_format();
    }

    fn process_render_events(&mut self) {
        for e in self.renderer.take_events() {
            match e {
                RenderEvent::Started { entry_id, at_frame, offset_secs } => {
                    self.markers.push_back(Marker { at_frame, entry_id, offset_secs });
                }
                RenderEvent::FormatChange(fmt) => self.pending_format = Some(fmt),
                RenderEvent::EndOfQueue => self.end_at = Some(self.renderer.frames_out()),
                RenderEvent::Failed { entry_id, error } => self.emit(EngineEvent::TrackFailed { entry_id, error }),
            }
        }
    }

    /// Bit-perfect: once everything already rendered has been heard, reopen at the new format.
    fn check_pending_format(&mut self) {
        let Some(fmt) = self.pending_format else { return };
        if self.played() < self.renderer.frames_out() && !self.shared.paused.load(Ordering::Relaxed) {
            return;
        }
        self.pending_format = None;
        // Markers already rendered refer to the old clock; re-base them to 0.
        let base = self.played();
        for m in &mut self.markers {
            m.at_frame = m.at_frame.saturating_sub(base);
        }
        if let Some(a) = &mut self.audible {
            a.at_frame = a.at_frame.saturating_sub(base);
        }
        if !self.open_output(Some(fmt)) {
            self.set_state(PlaybackState::Stopped);
        }
    }

    fn update_audible(&mut self) {
        let played = self.played();
        while self.markers.front().is_some_and(|m| m.at_frame <= played) {
            let m = self.markers.pop_front().expect("checked");
            self.emit(EngineEvent::TrackStarted { entry_id: m.entry_id });
            self.audible = Some(m);
            self.last_position = Instant::now() - POSITION_EVERY; // report position right away
        }
        if let Some(end) = self.end_at
            && played >= end
            && self.markers.is_empty()
        {
            self.end_at = None;
            self.audible = None;
            self.set_state(PlaybackState::Stopped);
            self.emit(EngineEvent::EndOfQueue);
            return;
        }
        if self.state == PlaybackState::Playing && self.last_position.elapsed() >= POSITION_EVERY {
            if let Some((entry_id, secs)) = self.audible_position() {
                self.emit(EngineEvent::Position { entry_id, secs });
            }
            self.last_position = Instant::now();
        }
    }
}
