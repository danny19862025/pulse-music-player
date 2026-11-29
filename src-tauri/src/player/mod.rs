//! Local-library player: joins the queue, the library and the audio engine,
//! and keeps the UI and the Windows media overlay in sync.
//!
//! This is the *local* section only. Streaming services (later phases) get
//! their own player, queue and audio path; nothing here is shared with them.

pub mod media;
pub mod queue;

use std::sync::{Arc, Mutex, MutexGuard};

use crossbeam_channel::Receiver;
use serde::Serialize;

use crate::audio::dsp::GainTags;
use crate::audio::engine::{Command, Engine, EngineEvent, PlaybackState};
use crate::audio::output::OutputFactory;
use crate::audio::renderer::{OutputFormat, PlayItem};
use crate::audio::http_stream::{self, RemoteSpec};
use crate::library::{Db, Track};
use crate::settings::{AudioSettings, Session};
use queue::{Entry, Queue, Repeat};

/// Going "previous" this far into a track restarts it instead.
const RESTART_THRESHOLD_SECS: f64 = 3.0;

/// Where a player gets its tracks: the local library, or your media server.
pub trait Catalog: Send + Sync + 'static {
    fn track(&self, id: i64) -> Option<Track>;
    /// Remote location to stream from; None = the local file at `track.meta.path`.
    fn remote(&self, _track: &Track) -> Option<RemoteSpec> {
        None
    }
}

/// The local music library.
pub struct LocalCatalog(pub Arc<Mutex<Db>>);

impl Catalog for LocalCatalog {
    fn track(&self, id: i64) -> Option<Track> {
        self.0.lock().ok()?.track(id).ok().flatten()
    }
}

/// Where the player reports changes (the Tauri app in production).
pub trait Notify: Send + Sync + 'static {
    fn snapshot(&self, s: &Snapshot);
    fn position(&self, secs: f64);
    fn queue_changed(&self);
    fn error(&self, message: &str);
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OutputInfo {
    pub description: String,
    pub format: OutputFormat,
    pub exclusive: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub state: PlaybackState,
    pub track: Option<Track>,
    pub entry_id: Option<u64>,
    pub position: f64,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub queue_version: u64,
    pub output: Option<OutputInfo>,
}

struct Inner {
    queue: Queue,
    state: PlaybackState,
    position: f64,
    track: Option<Track>,
    volume: f32,
    output: Option<OutputInfo>,
    /// Exclusive mode pins volume to 100 %.
    exclusive: bool,
}

type OnPlay = Box<dyn Fn() + Send + Sync>;

#[derive(Clone)]
pub struct Player {
    inner: Arc<Mutex<Inner>>,
    engine: Arc<Engine>,
    catalog: Arc<dyn Catalog>,
    notify: Arc<dyn Notify>,
    media: Arc<Mutex<Option<media::MediaOverlay>>>,
    /// Called when local playback starts (the source arbiter pauses other sources).
    on_play: Arc<Mutex<Option<OnPlay>>>,
}

impl Player {
    pub fn new(
        catalog: Arc<dyn Catalog>,
        notify: Arc<dyn Notify>,
        outputs: Box<dyn OutputFactory>,
        audio: &AudioSettings,
        volume: f32,
        session: Session,
    ) -> Self {
        let (tx, rx) = crossbeam_channel::unbounded();
        let engine = Arc::new(Engine::start(outputs, tx, audio.render(), volume));
        if audio.device.is_some() {
            engine.send(Command::SetDevice(audio.device.clone()));
        }
        let track = session.queue.current().and_then(|e| catalog.track(e.track_id));
        let inner = Inner {
            position: if track.is_some() { session.position_secs } else { 0.0 },
            queue: session.queue,
            state: PlaybackState::Stopped,
            track,
            volume,
            output: None,
            exclusive: audio.exclusive,
        };
        let player = Self {
            inner: Arc::new(Mutex::new(inner)),
            engine,
            catalog,
            notify,
            media: Arc::new(Mutex::new(None)),
            on_play: Arc::new(Mutex::new(None)),
        };
        let p = player.clone();
        std::thread::Builder::new()
            .name("player-events".into())
            .spawn(move || p.event_loop(rx))
            .expect("spawn player event thread");
        player
    }

    /// Attach the OS media overlay (needs a window handle, so it's created after the window).
    /// Register what to do when local playback starts (used by the source arbiter).
    pub fn on_play(&self, f: impl Fn() + Send + Sync + 'static) {
        *self.on_play.lock().unwrap() = Some(Box::new(f));
    }

    pub fn attach_media(&self, overlay: media::MediaOverlay) {
        *self.media.lock().unwrap() = Some(overlay);
        self.publish();
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn item(&self, e: Entry) -> Option<(PlayItem, Track)> {
        let t = self.catalog.track(e.track_id)?;
        let remote = self.catalog.remote(&t);
        let m = &t.meta;
        let item = PlayItem {
            entry_id: e.entry_id,
            track_id: t.id,
            path: m.path.clone().into(),
            gain: GainTags {
                track_gain: m.rg_track_gain,
                track_peak: m.rg_track_peak,
                album_gain: m.rg_album_gain,
                album_peak: m.rg_album_peak,
            },
            album: Some(format!("{}\u{1f}{}", m.album_artist, m.album)),
            track_no: m.track_no.map(|n| n + 1000 * m.disc_no.unwrap_or(1)),
            remote,
        };
        Some((item, t))
    }

    // ───────────── commands ─────────────

    pub fn play_tracks(&self, track_ids: &[i64], start: usize) {
        let entry = self.lock().queue.set(track_ids, start);
        self.notify.queue_changed();
        if let Some(e) = entry {
            self.start_entry(e, 0.0);
        }
    }

    pub fn enqueue(&self, track_ids: &[i64], next: bool) {
        let was_empty;
        {
            let mut g = self.lock();
            was_empty = g.queue.current().is_none();
            if was_empty {
                let len = g.queue.entries().len();
                g.queue.append(track_ids);
                if let Some(e) = g.queue.entries().get(len).copied() {
                    g.queue.jump(e.entry_id);
                }
            } else if next {
                g.queue.play_next(track_ids);
            } else {
                g.queue.append(track_ids);
            }
        }
        self.notify.queue_changed();
        self.sync_next();
        if was_empty {
            self.publish_current_track();
        }
    }

    fn start_entry(&self, e: Entry, offset: f64) {
        let Some((item, track)) = self.item(e) else {
            self.notify.error("That track is no longer in the library.");
            return;
        };
        {
            let mut g = self.lock();
            g.track = Some(track);
            g.position = offset;
        }
        self.engine.send(Command::Play(item, offset));
        self.sync_next();
        self.publish();
    }

    /// Tell the engine what follows the current entry (call after any queue change).
    fn sync_next(&self) {
        let next = self.lock().queue.peek_auto_next();
        let item = next.and_then(|e| self.item(e)).map(|(i, _)| i);
        // Streaming: start downloading the next track now so it joins gaplessly.
        if let Some(spec) = item.as_ref().and_then(|i| i.remote.as_ref()) {
            http_stream::prefetch(spec);
        }
        self.engine.send(Command::SetNext(item));
    }

    pub fn toggle(&self) {
        let (state, current, pos) = {
            let g = self.lock();
            (g.state, g.queue.current(), g.position)
        };
        match state {
            PlaybackState::Playing => self.engine.send(Command::Pause),
            PlaybackState::Paused => self.engine.send(Command::Resume),
            PlaybackState::Stopped => {
                if let Some(e) = current {
                    self.start_entry(e, pos);
                }
            }
        }
    }

    pub fn play(&self) {
        if self.lock().state != PlaybackState::Playing {
            self.toggle();
        }
    }

    pub fn pause(&self) {
        self.engine.send(Command::Pause);
    }

    /// Pause because another source started. In exclusive mode this also lets go of
    /// the audio device so the other source can use it; Resume reopens it.
    pub fn release(&self) {
        let exclusive = self.lock().exclusive;
        self.engine.send(if exclusive { Command::Suspend } else { Command::Pause });
    }

    pub fn stop(&self) {
        self.engine.send(Command::Stop);
        self.lock().position = 0.0;
        self.publish();
    }

    pub fn next(&self) {
        let e = self.lock().queue.next();
        self.notify.queue_changed();
        match e {
            Some(e) => self.start_entry(e, 0.0),
            None => self.stop(),
        }
    }

    pub fn previous(&self) {
        if self.lock().position > RESTART_THRESHOLD_SECS {
            self.seek(0.0);
            return;
        }
        let e = self.lock().queue.previous();
        self.notify.queue_changed();
        if let Some(e) = e {
            self.start_entry(e, 0.0);
        }
    }

    pub fn jump(&self, entry_id: u64) {
        let e = self.lock().queue.jump(entry_id);
        self.notify.queue_changed();
        if let Some(e) = e {
            self.start_entry(e, 0.0);
        }
    }

    pub fn seek(&self, secs: f64) {
        let stopped = {
            let mut g = self.lock();
            g.position = secs.max(0.0);
            g.state == PlaybackState::Stopped
        };
        if stopped {
            self.publish(); // applied when playback starts
        } else {
            self.engine.send(Command::Seek(secs.max(0.0)));
        }
    }

    pub fn set_volume(&self, v: f32) {
        let v = v.clamp(0.0, 1.0);
        self.lock().volume = v;
        self.engine.send(Command::SetVolume(v));
        self.publish();
    }

    pub fn set_shuffle(&self, on: bool) {
        self.lock().queue.set_shuffle(on);
        self.notify.queue_changed();
        self.sync_next();
        self.publish();
    }

    pub fn set_repeat(&self, r: Repeat) {
        self.lock().queue.set_repeat(r);
        self.sync_next();
        self.publish();
    }

    pub fn queue_remove(&self, entry_ids: &[u64]) {
        let (was_current, now_current) = {
            let mut g = self.lock();
            let cur = g.queue.current().map(|e| e.entry_id);
            g.queue.remove(entry_ids);
            (cur.is_some_and(|c| entry_ids.contains(&c)), g.queue.current())
        };
        self.notify.queue_changed();
        if was_current {
            match now_current {
                Some(e) if self.lock().state == PlaybackState::Playing => self.start_entry(e, 0.0),
                _ => {
                    self.stop();
                    self.publish_current_track();
                }
            }
        } else {
            self.sync_next();
        }
    }

    pub fn queue_move(&self, from: usize, to: usize) {
        self.lock().queue.move_entry(from, to);
        self.notify.queue_changed();
        self.sync_next();
    }

    pub fn queue_clear(&self) {
        self.engine.send(Command::Stop);
        {
            let mut g = self.lock();
            g.queue.clear();
            g.track = None;
            g.position = 0.0;
        }
        self.notify.queue_changed();
        self.publish();
    }

    pub fn apply_audio_settings(&self, audio: &AudioSettings) {
        self.lock().exclusive = audio.exclusive;
        self.engine.send(Command::SetSettings(audio.render()));
        self.engine.send(Command::SetDevice(audio.device.clone()));
        self.publish();
    }

    // ───────────── queries ─────────────

    pub fn queue(&self) -> (Vec<Entry>, Option<usize>) {
        let g = self.lock();
        (g.queue.entries().to_vec(), g.queue.current_index())
    }

    pub fn snapshot(&self) -> Snapshot {
        let g = self.lock();
        Snapshot {
            state: g.state,
            track: g.track.clone(),
            entry_id: g.queue.current().map(|e| e.entry_id),
            position: g.position,
            volume: g.volume,
            shuffle: g.queue.shuffle(),
            repeat: g.queue.repeat(),
            queue_version: g.queue.version(),
            output: g.output.clone(),
        }
    }

    pub fn session(&self) -> Session {
        let g = self.lock();
        Session { queue: g.queue.clone(), position_secs: g.position }
    }

    fn publish_current_track(&self) {
        let cur = self.lock().queue.current();
        let track = cur.and_then(|e| self.item(e)).map(|(_, t)| t);
        {
            let mut g = self.lock();
            g.track = track;
            g.position = 0.0;
        }
        self.publish();
    }

    fn publish(&self) {
        let s = self.snapshot();
        if let Some(m) = self.media.lock().unwrap().as_mut() {
            m.update(&s);
        }
        self.notify.snapshot(&s);
    }

    // ───────────── engine events ─────────────

    fn event_loop(&self, rx: Receiver<EngineEvent>) {
        for ev in rx {
            match ev {
                EngineEvent::TrackStarted { entry_id } => {
                    let changed = self.lock().queue.set_current(entry_id);
                    let cur = self.lock().queue.current();
                    if let Some((_, t)) = cur.and_then(|e| self.item(e)) {
                        let mut g = self.lock();
                        g.track = Some(t);
                        g.position = 0.0;
                    }
                    if changed {
                        self.notify.queue_changed();
                    }
                    self.sync_next();
                    self.publish();
                }
                EngineEvent::Position { entry_id, secs } => {
                    let current = self.lock().queue.current().map(|e| e.entry_id);
                    if current == Some(entry_id) {
                        self.lock().position = secs;
                        self.notify.position(secs);
                        if let Some(m) = self.media.lock().unwrap().as_mut() {
                            m.update_position(secs);
                        }
                    }
                }
                EngineEvent::State { state } => {
                    self.lock().state = state;
                    if state == PlaybackState::Playing
                        && let Some(f) = self.on_play.lock().unwrap().as_ref()
                    {
                        f();
                    }
                    self.publish();
                }
                EngineEvent::EndOfQueue => {
                    {
                        let mut g = self.lock();
                        g.state = PlaybackState::Stopped;
                        g.position = 0.0;
                    }
                    self.publish();
                }
                EngineEvent::TrackFailed { error, .. } => {
                    self.notify.error(&format!("Skipped a track that couldn't be played: {error}"))
                }
                EngineEvent::Output { description, format, exclusive } => {
                    self.lock().output = Some(OutputInfo { description, format, exclusive });
                    self.publish();
                }
                EngineEvent::OutputError { message } => self.notify.error(&message),
            }
        }
    }
}
