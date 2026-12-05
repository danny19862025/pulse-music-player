//! IPC commands called by the UI: local library, players, settings and sources.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::app::AppState;
use crate::audio::output::{DeviceInfo, cpal_backend};
use crate::library::playlists::{ImportReport, Playlist};
use crate::library::{Album, Artist, LibraryStats, SearchResults, Track};
use crate::player::Snapshot;
use crate::player::queue::Repeat;
use crate::settings::{AppSettings, AudioSettings};

type Res<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

// ───────────────────────────── library ─────────────────────────────

#[tauri::command]
pub fn library_stats(s: State<AppState>) -> Res<LibraryStats> {
    s.db.lock().unwrap().stats().map_err(err)
}

#[tauri::command]
pub fn library_albums(s: State<AppState>) -> Res<Vec<Album>> {
    s.db.lock().unwrap().albums().map_err(err)
}

#[tauri::command]
pub fn library_recent(s: State<AppState>, limit: u32) -> Res<Vec<Album>> {
    s.db.lock().unwrap().recently_added(limit).map_err(err)
}

#[tauri::command]
pub fn library_artists(s: State<AppState>) -> Res<Vec<Artist>> {
    s.db.lock().unwrap().artists().map_err(err)
}

#[tauri::command]
pub fn library_artist_albums(s: State<AppState>, name: String) -> Res<Vec<Album>> {
    s.db.lock().unwrap().artist_albums(&name).map_err(err)
}

#[tauri::command]
pub fn library_album_tracks(s: State<AppState>, album_id: i64) -> Res<Vec<Track>> {
    s.db.lock().unwrap().album_tracks(album_id).map_err(err)
}

#[tauri::command]
pub fn library_tracks(s: State<AppState>, limit: u32, offset: u32) -> Res<Vec<Track>> {
    s.db.lock().unwrap().tracks(limit, offset).map_err(err)
}

#[tauri::command]
pub fn library_track_ids(s: State<AppState>) -> Res<Vec<i64>> {
    s.db.lock().unwrap().track_ids().map_err(err)
}

#[tauri::command]
pub fn library_search(s: State<AppState>, query: String) -> Res<SearchResults> {
    s.db.lock().unwrap().search(&query, 100).map_err(err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    folders: Vec<PathBuf>,
    scanning: bool,
    artwork_dir: PathBuf,
    watch_folders: bool,
}

#[tauri::command]
pub fn library_info(s: State<AppState>) -> LibraryInfo {
    let st = s.settings.lock().unwrap();
    LibraryInfo {
        folders: st.music_folders.clone(),
        scanning: s.is_scanning(),
        artwork_dir: s.artwork_dir.clone(),
        watch_folders: st.watch_folders,
    }
}

#[tauri::command]
pub fn library_add_folder(app: AppHandle, s: State<AppState>, path: PathBuf) -> Res<()> {
    if !path.is_dir() {
        return Err(format!("{} is not a folder", path.display()));
    }
    {
        let mut st = s.settings.lock().unwrap();
        if st.music_folders.iter().any(|f| path.starts_with(f)) {
            return Err("That folder is already in your library.".into());
        }
        // Adding a parent replaces any of its sub-folders.
        st.music_folders.retain(|f| !f.starts_with(&path));
        st.music_folders.push(path);
    }
    s.save_settings()?;
    AppState::restart_watcher(&app);
    AppState::start_scan(&app);
    Ok(())
}

#[tauri::command]
pub fn library_remove_folder(app: AppHandle, s: State<AppState>, path: PathBuf) -> Res<usize> {
    s.settings.lock().unwrap().music_folders.retain(|f| f != &path);
    s.save_settings()?;
    let removed = crate::library::scanner::forget_root(&mut s.db.lock().unwrap(), &path).map_err(err)?;
    AppState::restart_watcher(&app);
    Ok(removed)
}

#[tauri::command]
pub fn library_rescan(app: AppHandle) {
    AppState::start_scan(&app);
}

#[tauri::command]
pub fn library_set_watch(app: AppHandle, s: State<AppState>, enabled: bool) -> Res<()> {
    s.settings.lock().unwrap().watch_folders = enabled;
    s.save_settings()?;
    AppState::restart_watcher(&app);
    Ok(())
}

// ───────────────────────────── player ─────────────────────────────
// Player and queue commands take an optional source: "server" drives the media
// server's own player; anything else (or nothing) drives the local one.

fn pick<'a>(s: &'a State<AppState>, source: Option<SourceId>) -> &'a crate::player::Player {
    if source == Some(SourceId::Server) { &s.server_player } else { &s.player }
}

#[tauri::command]
pub fn player_snapshot(s: State<AppState>, source: Option<SourceId>) -> Snapshot {
    pick(&s, source).snapshot()
}

#[tauri::command]
pub fn player_play_tracks(s: State<AppState>, track_ids: Vec<i64>, start: usize, source: Option<SourceId>) {
    pick(&s, source).play_tracks(&track_ids, start);
}

#[tauri::command]
pub fn player_play_album(s: State<AppState>, album_id: i64, start: usize) -> Res<()> {
    let ids: Vec<i64> = s.db.lock().unwrap().album_tracks(album_id).map_err(err)?.iter().map(|t| t.id).collect();
    s.player.play_tracks(&ids, start);
    Ok(())
}

#[tauri::command]
pub fn player_play_playlist(s: State<AppState>, playlist_id: i64, start: usize) -> Res<()> {
    let ids = s.db.lock().unwrap().playlist_track_ids(playlist_id).map_err(err)?;
    s.player.play_tracks(&ids, start);
    Ok(())
}

#[tauri::command]
pub fn player_enqueue(s: State<AppState>, track_ids: Vec<i64>, next: bool, source: Option<SourceId>) {
    pick(&s, source).enqueue(&track_ids, next);
}

#[tauri::command]
pub fn player_toggle(s: State<AppState>, source: Option<SourceId>) {
    pick(&s, source).toggle();
}

#[tauri::command]
pub fn player_next(s: State<AppState>, source: Option<SourceId>) {
    pick(&s, source).next();
}

#[tauri::command]
pub fn player_previous(s: State<AppState>, source: Option<SourceId>) {
    pick(&s, source).previous();
}

#[tauri::command]
pub fn player_stop(s: State<AppState>, source: Option<SourceId>) {
    pick(&s, source).stop();
}

#[tauri::command]
pub fn player_seek(s: State<AppState>, secs: f64, source: Option<SourceId>) {
    pick(&s, source).seek(secs);
}

#[tauri::command]
pub fn player_set_volume(s: State<AppState>, volume: f32) -> Res<()> {
    s.player.set_volume(volume);
    s.server_player.set_volume(volume);
    s.settings.lock().unwrap().volume = volume.clamp(0.0, 1.0);
    s.save_settings()
}

#[tauri::command]
pub fn player_set_shuffle(s: State<AppState>, on: bool, source: Option<SourceId>) {
    pick(&s, source).set_shuffle(on);
}

#[tauri::command]
pub fn player_set_repeat(s: State<AppState>, mode: Repeat, source: Option<SourceId>) {
    pick(&s, source).set_repeat(mode);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    entry_id: u64,
    track: Track,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueView {
    items: Vec<QueueItem>,
    current_index: Option<usize>,
}

#[tauri::command]
pub fn queue_get(s: State<AppState>, source: Option<SourceId>) -> Res<QueueView> {
    let (entries, current_index) = pick(&s, source).queue();
    let ids: Vec<i64> = entries.iter().map(|e| e.track_id).collect();
    let tracks = if source == Some(SourceId::Server) {
        use crate::player::Catalog;
        ids.iter().filter_map(|id| s.server.track(*id)).collect()
    } else {
        s.db.lock().unwrap().tracks_by_ids(&ids).map_err(err)?
    };
    let items = entries
        .iter()
        .filter_map(|e| {
            tracks.iter().find(|t| t.id == e.track_id).map(|t| QueueItem { entry_id: e.entry_id, track: t.clone() })
        })
        .collect();
    Ok(QueueView { items, current_index })
}

#[tauri::command]
pub fn queue_jump(s: State<AppState>, entry_id: u64, source: Option<SourceId>) {
    pick(&s, source).jump(entry_id);
}

#[tauri::command]
pub fn queue_remove(s: State<AppState>, entry_ids: Vec<u64>, source: Option<SourceId>) {
    pick(&s, source).queue_remove(&entry_ids);
}

#[tauri::command]
pub fn queue_move(s: State<AppState>, from: usize, to: usize, source: Option<SourceId>) {
    pick(&s, source).queue_move(from, to);
}

#[tauri::command]
pub fn queue_clear(s: State<AppState>, source: Option<SourceId>) {
    pick(&s, source).queue_clear();
}

// ───────────────────────────── playlists ─────────────────────────────

#[tauri::command]
pub fn playlists_list(s: State<AppState>) -> Res<Vec<Playlist>> {
    s.db.lock().unwrap().playlists().map_err(err)
}

#[tauri::command]
pub fn playlist_create(s: State<AppState>, name: String, track_ids: Option<Vec<i64>>) -> Res<i64> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Playlist name can't be empty.".into());
    }
    let mut db = s.db.lock().unwrap();
    let id = db.create_playlist(name).map_err(err)?;
    if let Some(ids) = track_ids {
        db.add_to_playlist(id, &ids).map_err(err)?;
    }
    Ok(id)
}

#[tauri::command]
pub fn playlist_rename(s: State<AppState>, id: i64, name: String) -> Res<()> {
    s.db.lock().unwrap().rename_playlist(id, &name).map_err(err)
}

#[tauri::command]
pub fn playlist_delete(s: State<AppState>, id: i64) -> Res<()> {
    s.db.lock().unwrap().delete_playlist(id).map_err(err)
}

#[tauri::command]
pub fn playlist_tracks(s: State<AppState>, id: i64) -> Res<Vec<Track>> {
    s.db.lock().unwrap().playlist_tracks(id).map_err(err)
}

#[tauri::command]
pub fn playlist_add(s: State<AppState>, id: i64, track_ids: Vec<i64>) -> Res<()> {
    s.db.lock().unwrap().add_to_playlist(id, &track_ids).map_err(err)
}

#[tauri::command]
pub fn playlist_set(s: State<AppState>, id: i64, track_ids: Vec<i64>) -> Res<()> {
    s.db.lock().unwrap().set_playlist_tracks(id, &track_ids).map_err(err)
}

#[tauri::command]
pub fn playlist_import(s: State<AppState>, path: PathBuf) -> Res<ImportReport> {
    s.db.lock().unwrap().import_m3u(&path)
}

#[tauri::command]
pub fn playlist_export(s: State<AppState>, id: i64, path: PathBuf) -> Res<usize> {
    s.db.lock().unwrap().export_m3u(id, &path)
}

// ───────────────────────────── settings ─────────────────────────────

#[tauri::command]
pub fn settings_get(s: State<AppState>) -> AppSettings {
    s.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn settings_set_audio(s: State<AppState>, audio: AudioSettings) -> Res<()> {
    // Both of Pulse's own players (local library and your server) share the audio settings.
    s.player.apply_audio_settings(&audio);
    s.server_player.apply_audio_settings(&audio);
    s.settings.lock().unwrap().audio = audio;
    s.save_settings()
}

#[tauri::command]
pub fn settings_set_ui(s: State<AppState>, ui: serde_json::Value) -> Res<()> {
    s.settings.lock().unwrap().ui = ui;
    s.save_settings()
}

#[tauri::command]
pub fn audio_devices() -> Vec<DeviceInfo> {
    cpal_backend::list_devices()
}

// ───────────────────────────── sources (streaming services) ─────────────────────────────

use crate::sources::{self, ServiceSettings, SourceId, SourceStatus};

#[tauri::command]
pub fn sources_status(s: State<AppState>) -> Vec<SourceStatus> {
    let cfg = s.settings.lock().unwrap().services.clone();
    let active = s.arbiter.active();
    SourceId::ALL.iter().map(|id| sources::status(*id, &cfg, s.secrets.as_ref(), active)).collect()
}

#[tauri::command]
pub fn services_get(s: State<AppState>) -> ServiceSettings {
    s.settings.lock().unwrap().services.clone()
}

#[tauri::command]
pub fn services_set(app: AppHandle, s: State<AppState>, mut services: ServiceSettings) -> Res<()> {
    // The server is set up only through server_connect.
    services.server = s.settings.lock().unwrap().services.server.clone();
    s.spotify.client.set_client_id(crate::sources::spotify_client_id(&services));
    s.settings.lock().unwrap().services = services;
    s.save_settings()?;
    let _ = tauri::Emitter::emit(&app, "sources://changed", ());
    Ok(())
}

/// Store a credential for a source. Only that source's known keys are accepted, and
/// values can never be read back by the UI.
#[tauri::command]
pub fn source_set_secret(app: AppHandle, s: State<AppState>, source: SourceId, key: String, value: String) -> Res<()> {
    if source == SourceId::Server {
        return Err("Use the My server section to connect.".into());
    }
    if !source.secret_keys().contains(&key.as_str()) {
        return Err(format!("{} doesn't use a credential called {key}", source.name()));
    }
    if value.trim().is_empty() {
        return Err("Value can't be empty.".into());
    }
    s.secrets.set(source.key(), &key, value.trim()).map_err(err)?;
    let _ = tauri::Emitter::emit(&app, "sources://changed", ());
    Ok(())
}

/// Sign out: delete every stored credential for the source.
#[tauri::command]
pub fn source_disconnect(app: AppHandle, s: State<AppState>, source: SourceId) -> Res<()> {
    if source == SourceId::Server {
        s.server_player.stop();
        s.server_player.queue_clear();
        s.server.set_client(None);
    }
    s.secrets.delete_all(source.key(), source.secret_keys()).map_err(err)?;
    let _ = tauri::Emitter::emit(&app, "sources://changed", ());
    Ok(())
}

// ───────────────────────────── web apps (YouTube Music, Apple Music) ─────────────────────────────

use crate::webapps::{WebApp, WebAppState};

fn webapp(source: SourceId) -> Res<WebApp> {
    WebApp::from_source(source).ok_or_else(|| format!("{} isn't a web app source", source.name()))
}

#[tauri::command]
pub fn webapps_state(s: State<AppState>) -> std::collections::HashMap<WebApp, WebAppState> {
    s.webapps.states()
}

/// Show the service inside the main window at `bounds` (creating it on first use).
/// Must be async: on Windows, creating a webview from a synchronous command
/// blocks it from loading (it stays blank).
#[tauri::command]
pub async fn webapp_show(s: State<'_, AppState>, source: SourceId, bounds: crate::webapps::Bounds) -> Res<()> {
    s.webapps.show(webapp(source)?, bounds)
}

/// Hide it when you leave its section. It keeps playing.
#[tauri::command]
pub async fn webapp_hide(s: State<'_, AppState>, source: SourceId) -> Res<()> {
    s.webapps.hide(webapp(source)?);
    Ok(())
}

#[tauri::command]
pub fn webapp_set_muted(s: State<AppState>, source: SourceId, muted: bool) -> Res<()> {
    s.webapps.set_muted(webapp(source)?, muted);
    Ok(())
}

#[tauri::command]
pub async fn webapp_close(s: State<'_, AppState>, source: SourceId) -> Res<()> {
    s.webapps.close(webapp(source)?);
    Ok(())
}

/// Sign out by deleting the service's isolated profile.
#[tauri::command]
pub async fn webapp_clear_data(s: State<'_, AppState>, source: SourceId) -> Res<()> {
    s.webapps.clear_data(webapp(source)?)
}

// ───────────────────────────── theme files ─────────────────────────────

const THEME_MAX_BYTES: u64 = 64 * 1024;

fn theme_path_ok(path: &std::path::Path) -> Res<()> {
    if path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() != Some("json") {
        return Err("Theme files must be .json".into());
    }
    Ok(())
}

/// Read a theme file the user picked (JSON only, small files only).
#[tauri::command]
pub fn read_text_file(path: PathBuf) -> Res<String> {
    theme_path_ok(&path)?;
    let len = std::fs::metadata(&path).map_err(err)?.len();
    if len > THEME_MAX_BYTES {
        return Err("That file is too large to be a theme.".into());
    }
    std::fs::read_to_string(&path).map_err(err)
}

/// Write a theme file to a location the user picked in a save dialog.
#[tauri::command]
pub fn write_text_file(path: PathBuf, contents: String) -> Res<()> {
    theme_path_ok(&path)?;
    if contents.len() as u64 > THEME_MAX_BYTES {
        return Err("Theme too large.".into());
    }
    std::fs::write(&path, contents).map_err(err)
}

// ───────────────────────────── mini player ─────────────────────────────

/// Open the mini player (small, always on top), or close it if it's open.
/// Async: creating windows from a synchronous command blocks their webview on Windows.
#[tauri::command]
pub async fn mini_toggle(app: AppHandle) -> Res<bool> {
    use tauri::Manager;
    if let Some(w) = app.get_webview_window("mini") {
        w.close().map_err(err)?;
        return Ok(false);
    }
    let mut b = tauri::WebviewWindowBuilder::new(&app, "mini", tauri::WebviewUrl::App("mini".into()))
        .title("Pulse mini player")
        .inner_size(380.0, 112.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(false);
    // First time: bottom-right of the screen the main window is on.
    if let Some(m) = app.get_webview_window("main").and_then(|w| w.current_monitor().ok().flatten()) {
        let s = m.scale_factor();
        let (pos, size) = (m.position().to_logical::<f64>(s), m.size().to_logical::<f64>(s));
        b = b.position(pos.x + size.width - 400.0, pos.y + size.height - 170.0);
    }
    b.build().map_err(err)?;
    Ok(true)
}
