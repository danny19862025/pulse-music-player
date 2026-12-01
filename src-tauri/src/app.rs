//! App state and wiring between the Tauri runtime and the core modules.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::audio::output::SystemOutputs;
use crate::library::Db;
use crate::library::scanner::{self, ScanReport};
use crate::library::watcher::FolderWatcher;
use crate::player::media::{MediaAction, MediaOverlay};
use crate::player::{Notify, Player, Snapshot};
use crate::secrets::{KeyringStore, SecretStore};
use crate::settings::{self, AppSettings, Session};
use crate::sources::{Arbiter, SourceControl, SourceId};
use crate::spotify::Spotify;
use crate::spotify::service::{PollOutcome, SpotifyControl, SpotifyService, spawn_poller};

pub struct AppState {
    pub db: Arc<Mutex<Db>>,
    pub db_path: PathBuf,
    pub artwork_dir: PathBuf,
    settings_path: PathBuf,
    session_path: PathBuf,
    pub settings: Mutex<AppSettings>,
    pub player: Player,
    /// OS credential store (tokens and keys never go anywhere else).
    pub secrets: Arc<dyn SecretStore>,
    /// Ensures only one source plays at a time.
    pub arbiter: Arc<Arbiter>,
    pub spotify: Arc<SpotifyService>,
    pub webapps: Arc<crate::webapps::WebApps>,
    pub youtube: Arc<crate::youtube::YouTube>,
    /// Your Jellyfin / Subsonic server: its own catalog and its own player and queue.
    pub server: Arc<crate::server::ServerCatalog>,
    pub server_player: Player,
    scanning: AtomicBool,
    rescan_again: AtomicBool,
    watcher: Mutex<Option<FolderWatcher>>,
}

/// Forwards player changes to the UI as events ("player://…" or "server://…").
struct UiNotify(AppHandle, &'static str);

impl Notify for UiNotify {
    fn snapshot(&self, s: &Snapshot) {
        let _ = self.0.emit(&format!("{}://snapshot", self.1), s);
    }
    fn position(&self, secs: f64) {
        let _ = self.0.emit(&format!("{}://position", self.1), secs);
    }
    fn queue_changed(&self) {
        let _ = self.0.emit(&format!("{}://queue", self.1), ());
    }
    fn error(&self, message: &str) {
        let _ = self.0.emit("app://error", message);
    }
}

/// Lets the arbiter pause one of Pulse's own players (local or server) when
/// another source starts.
struct PlayerControl(Player);

impl SourceControl for PlayerControl {
    fn pause(&self) {
        self.0.release();
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanFinished {
    report: ScanReport,
}

impl AppState {
    pub fn init(app: &AppHandle) -> Result<Self, String> {
        let data = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
        let config = app.path().app_config_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
        let db_path = data.join("library.db");
        let artwork_dir = data.join("artwork");
        let settings_path = config.join("settings.json");
        let session_path = config.join("session.json");

        let db = Arc::new(Mutex::new(Db::open(&db_path).map_err(|e| format!("library database: {e}"))?));
        let s: AppSettings = settings::load(&settings_path);
        let session: Session = settings::load(&session_path);
        let player = Player::new(
            Arc::new(crate::player::LocalCatalog(db.clone())),
            Arc::new(UiNotify(app.clone(), "player")),
            Box::new(SystemOutputs),
            &s.audio,
            s.volume,
            session,
        );

        let arbiter = Arc::new(Arbiter::default());
        arbiter.register(SourceId::Local, Arc::new(PlayerControl(player.clone())));

        // Your media server gets a separate player: its queue and audio never mix with local files.
        let server = Arc::new(crate::server::ServerCatalog::default());
        let server_player = Player::new(
            server.clone(),
            Arc::new(UiNotify(app.clone(), "server")),
            Box::new(SystemOutputs),
            &s.audio,
            s.volume,
            Session::default(),
        );
        arbiter.register(SourceId::Server, Arc::new(PlayerControl(server_player.clone())));
        for (p, id) in [(&player, SourceId::Local), (&server_player, SourceId::Server)] {
            let (arb, events) = (arbiter.clone(), app.clone());
            p.on_play(move || {
                if arb.activate(id) {
                    let _ = events.emit("sources://changed", ());
                }
            });
        }

        // Spotify: its own client, state and control; it never shares anything with the local player.
        let secrets: Arc<dyn SecretStore> = Arc::new(KeyringStore);
        let spotify = SpotifyService::new(Arc::new(Spotify::new(
            secrets.clone(),
            crate::sources::spotify_client_id(&s.services),
        )));
        arbiter.register(SourceId::Spotify, Arc::new(SpotifyControl(spotify.clone())));
        let (handle, arb) = (app.clone(), arbiter.clone());
        spawn_poller(spotify.clone(), arbiter.clone(), move |outcome| match outcome {
            PollOutcome::Changed(st) => {
                let _ = handle.emit("spotify://state", st);
            }
            PollOutcome::TookOver(st) => {
                arb.activate(SourceId::Spotify);
                let _ = handle.emit("spotify://state", st);
                let _ = handle.emit("sources://changed", ());
                let _ = handle.emit("app://info", "Spotify started playing on this PC, so local playback was paused.");
            }
            PollOutcome::SignedOut => {
                let _ = handle.emit("sources://changed", ());
                let _ = handle
                    .emit("app://error", "Your Spotify sign-in has expired. Connect again in the Spotify section.");
            }
            PollOutcome::Unchanged | PollOutcome::Wait(_) => {}
        });

        let webapps = crate::webapps::WebApps::new(app.clone(), arbiter.clone(), data.join("webapps"));
        let youtube = Arc::new(crate::youtube::YouTube::new(
            secrets.clone(),
            crate::sources::youtube_client(&s.services, secrets.as_ref()),
        ));

        let state = Self {
            server,
            server_player,
            secrets,
            spotify,
            webapps,
            youtube,
            arbiter,
            db,
            db_path,
            artwork_dir,
            settings_path,
            session_path,
            settings: Mutex::new(s),
            player,
            scanning: AtomicBool::new(false),
            rescan_again: AtomicBool::new(false),
            watcher: Mutex::new(None),
        };
        state.reconnect_server();
        Ok(state)
    }

    /// Rebuild the server client from saved settings and the credential store.
    pub fn reconnect_server(&self) {
        let cfg = self.settings.lock().unwrap().services.server.clone();
        self.server.set_client(crate::server::client_from(&cfg, self.secrets.as_ref()));
    }

    pub fn save_settings(&self) -> Result<(), String> {
        let s = self.settings.lock().unwrap().clone();
        settings::save(&self.settings_path, &s).map_err(|e| e.to_string())
    }

    pub fn save_session(&self) {
        if let Err(e) = settings::save(&self.session_path, &self.player.session()) {
            log::warn!("could not save session: {e}");
        }
    }

    pub fn folders(&self) -> Vec<PathBuf> {
        self.settings.lock().unwrap().music_folders.clone()
    }

    /// (Re)start watching the music folders if enabled.
    pub fn restart_watcher(app: &AppHandle) {
        let state = app.state::<AppState>();
        let (folders, enabled) = {
            let s = state.settings.lock().unwrap();
            (s.music_folders.clone(), s.watch_folders)
        };
        let mut w = state.watcher.lock().unwrap();
        *w = None;
        if enabled && !folders.is_empty() {
            let handle = app.clone();
            match FolderWatcher::start(&folders, move || AppState::start_scan(&handle)) {
                Ok(fw) => *w = Some(fw),
                Err(e) => log::warn!("folder watching unavailable: {e}"),
            }
        }
    }

    /// Scan in the background on a separate connection (WAL lets the UI keep reading).
    pub fn start_scan(app: &AppHandle) {
        let state = app.state::<AppState>();
        if state.scanning.swap(true, Ordering::SeqCst) {
            state.rescan_again.store(true, Ordering::SeqCst);
            return;
        }
        let app = app.clone();
        std::thread::Builder::new()
            .name("library-scan".into())
            .spawn(move || {
                loop {
                    let state = app.state::<AppState>();
                    let folders = state.folders();
                    let result = Db::open(&state.db_path).map_err(|e| e.to_string()).and_then(|mut db| {
                        let progress_app = app.clone();
                        scanner::scan(&mut db, &folders, &state.artwork_dir, move |p| {
                            let _ = progress_app.emit("library://scan-progress", p);
                        })
                        .map_err(|e| e.to_string())
                    });
                    match result {
                        Ok(report) => {
                            let _ = app.emit("library://changed", ScanFinished { report });
                        }
                        Err(e) => {
                            let _ = app.emit("app://error", format!("Library scan failed: {e}"));
                        }
                    }
                    if !state.rescan_again.swap(false, Ordering::SeqCst) {
                        state.scanning.store(false, Ordering::SeqCst);
                        break;
                    }
                }
            })
            .expect("spawn scan thread");
    }

    pub fn is_scanning(&self) -> bool {
        self.scanning.load(Ordering::SeqCst)
    }

    /// Hook the Windows media overlay (media keys, volume flyout) to the main window.
    pub fn attach_media_overlay(app: &AppHandle) {
        let state = app.state::<AppState>();
        #[cfg(windows)]
        let hwnd = app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map(|h| h.0);
        #[cfg(not(windows))]
        let hwnd = None;

        // Actions go through a channel so overlay callbacks never re-enter the player's locks.
        let (tx, rx) = std::sync::mpsc::channel::<MediaAction>();
        let (local, server) = (state.player.clone(), state.server_player.clone());
        let (arbiter, spotify) = (state.arbiter.clone(), state.spotify.clone());
        std::thread::Builder::new()
            .name("media-keys".into())
            .spawn(move || {
                for a in rx {
                    // Media keys control whichever source is active.
                    if matches!(arbiter.active(), SourceId::Apple | SourceId::Youtube | SourceId::Soundcloud) {
                        continue; // the web app handles its own media keys
                    }
                    if arbiter.active() == SourceId::Spotify {
                        let sp = spotify.clone();
                        tauri::async_runtime::spawn(async move {
                            let c = &sp.client;
                            let r = match a {
                                MediaAction::Toggle if sp.is_playing() => c.pause().await,
                                MediaAction::Toggle | MediaAction::Play => c.resume(None).await,
                                MediaAction::Pause | MediaAction::Stop => c.pause().await,
                                MediaAction::Next => c.next().await,
                                MediaAction::Previous => c.previous().await,
                                MediaAction::SeekTo(s) => c.seek((s * 1000.0) as u64).await,
                                MediaAction::SeekBy(d) => {
                                    let pos = sp.state().and_then(|s| s.progress_ms).unwrap_or(0) as f64 / 1000.0;
                                    c.seek(((pos + d).max(0.0) * 1000.0) as u64).await
                                }
                            };
                            if let Err(e) = r {
                                log::warn!("spotify media key: {e}");
                            }
                        });
                        continue;
                    }
                    let player = if arbiter.active() == SourceId::Server { &server } else { &local };
                    match a {
                        MediaAction::Toggle => player.toggle(),
                        MediaAction::Play => player.play(),
                        MediaAction::Pause => player.pause(),
                        MediaAction::Stop => player.stop(),
                        MediaAction::Next => player.next(),
                        MediaAction::Previous => player.previous(),
                        MediaAction::SeekTo(s) => player.seek(s),
                        MediaAction::SeekBy(d) => player.seek(player.snapshot().position + d),
                    }
                }
            })
            .expect("spawn media key thread");
        match MediaOverlay::new(hwnd, state.artwork_dir.clone(), move |a| {
            let _ = tx.send(a);
        }) {
            Ok(overlay) => state.player.attach_media(overlay),
            Err(e) => log::warn!("media overlay unavailable: {e}"),
        }
    }
}
