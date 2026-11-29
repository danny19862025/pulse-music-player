//! IPC commands for the Spotify section. Spotify data never enters the local
//! library or queue; playback is remote-controlled through Spotify Connect.

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;

use crate::app::AppState;
use crate::sources::SourceId;
use crate::spotify::SpotifyError;
use crate::spotify::models::*;

/// Error the UI can act on (`kind` drives e.g. the device picker), with a readable message.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CmdError {
    kind: &'static str,
    message: String,
}

impl From<SpotifyError> for CmdError {
    fn from(e: SpotifyError) -> Self {
        let kind = match &e {
            SpotifyError::NotConfigured => "notConfigured",
            SpotifyError::NotConnected => "notConnected",
            SpotifyError::NeedsReauth => "needsReauth",
            SpotifyError::NoActiveDevice => "noActiveDevice",
            SpotifyError::PremiumRequired => "premiumRequired",
            SpotifyError::RateLimited(_) => "rateLimited",
            SpotifyError::Api(..) => "api",
            SpotifyError::Network(_) => "network",
            SpotifyError::SignIn(_) => "signIn",
        };
        Self { kind, message: e.to_string() }
    }
}

type Res<T> = Result<T, CmdError>;

fn refresh_soon(app: &AppHandle, s: &State<'_, AppState>) {
    let (svc, app) = (s.spotify.clone(), app.clone());
    tauri::async_runtime::spawn(async move {
        let st = svc.refresh_now().await;
        let _ = app.emit("spotify://state", st);
    });
}

#[tauri::command]
pub async fn spotify_sign_in(app: AppHandle, s: State<'_, AppState>) -> Res<()> {
    let opener = app.clone();
    s.spotify
        .client
        .sign_in(move |url| {
            opener.opener().open_url(url, None::<&str>).map_err(|e| format!("couldn't open your browser: {e}"))
        })
        .await?;
    let _ = app.emit("sources://changed", ());
    Ok(())
}

#[tauri::command]
pub async fn spotify_disconnect(app: AppHandle, s: State<'_, AppState>) -> Res<()> {
    s.spotify.client.disconnect().await;
    let _ = app.emit("sources://changed", ());
    Ok(())
}

#[tauri::command]
pub async fn spotify_me(s: State<'_, AppState>) -> Res<Me> {
    Ok(s.spotify.client.me().await?)
}

#[tauri::command]
pub async fn spotify_playlists(s: State<'_, AppState>, offset: u32) -> Res<Paging<Playlist>> {
    Ok(s.spotify.client.playlists(offset).await?)
}

#[tauri::command]
pub async fn spotify_playlist(s: State<'_, AppState>, id: String) -> Res<Playlist> {
    Ok(s.spotify.client.playlist(&id).await?)
}

#[tauri::command]
pub async fn spotify_playlist_items(s: State<'_, AppState>, id: String, offset: u32) -> Res<Paging<PlaylistItem>> {
    Ok(s.spotify.client.playlist_items(&id, offset).await?)
}

#[tauri::command]
pub async fn spotify_saved_albums(s: State<'_, AppState>, offset: u32) -> Res<Paging<SavedAlbum>> {
    Ok(s.spotify.client.saved_albums(offset).await?)
}

#[tauri::command]
pub async fn spotify_saved_tracks(s: State<'_, AppState>, offset: u32) -> Res<Paging<SavedTrack>> {
    Ok(s.spotify.client.saved_tracks(offset).await?)
}

#[tauri::command]
pub async fn spotify_album(s: State<'_, AppState>, id: String) -> Res<Album> {
    Ok(s.spotify.client.album(&id).await?)
}

#[tauri::command]
pub async fn spotify_album_tracks(s: State<'_, AppState>, id: String, offset: u32) -> Res<Paging<Track>> {
    Ok(s.spotify.client.album_tracks(&id, offset).await?)
}

#[tauri::command]
pub async fn spotify_search(s: State<'_, AppState>, query: String, offset: u32) -> Res<SearchResults> {
    Ok(s.spotify.client.search(&query, offset).await?)
}

#[tauri::command]
pub fn spotify_state(s: State<'_, AppState>) -> Option<PlaybackState> {
    s.spotify.state()
}

#[tauri::command]
pub async fn spotify_devices(s: State<'_, AppState>) -> Res<Vec<Device>> {
    Ok(s.spotify.client.devices().await?)
}

#[tauri::command]
pub async fn spotify_queue(s: State<'_, AppState>) -> Res<Queue> {
    Ok(s.spotify.client.queue().await?)
}

/// Play a Spotify context (album/playlist/artist) or list of track URIs.
/// Makes Spotify the active source first, which pauses local playback.
#[tauri::command]
pub async fn spotify_play(
    app: AppHandle,
    s: State<'_, AppState>,
    context_uri: Option<String>,
    uris: Option<Vec<String>>,
    offset: Option<u32>,
) -> Res<()> {
    let device = s.settings.lock().unwrap().services.spotify.device_id.clone();
    if s.arbiter.activate(SourceId::Spotify) {
        let _ = app.emit("sources://changed", ());
    }
    let c = &s.spotify.client;
    let r = c.play(device.as_deref(), context_uri.as_deref(), uris.as_deref(), offset).await;
    // A saved device may be offline; retry on whatever device Spotify considers active.
    let r = match r {
        Err(SpotifyError::NoActiveDevice | SpotifyError::Api(404, _)) if device.is_some() => {
            c.play(None, context_uri.as_deref(), uris.as_deref(), offset).await
        }
        other => other,
    };
    r?;
    refresh_soon(&app, &s);
    Ok(())
}

#[tauri::command]
pub async fn spotify_toggle(app: AppHandle, s: State<'_, AppState>) -> Res<()> {
    if s.spotify.is_playing() {
        s.spotify.client.pause().await?;
    } else {
        if s.arbiter.activate(SourceId::Spotify) {
            let _ = app.emit("sources://changed", ());
        }
        s.spotify.client.resume(None).await?;
    }
    refresh_soon(&app, &s);
    Ok(())
}

#[tauri::command]
pub async fn spotify_next(app: AppHandle, s: State<'_, AppState>) -> Res<()> {
    s.spotify.client.next().await?;
    refresh_soon(&app, &s);
    Ok(())
}

#[tauri::command]
pub async fn spotify_previous(app: AppHandle, s: State<'_, AppState>) -> Res<()> {
    s.spotify.client.previous().await?;
    refresh_soon(&app, &s);
    Ok(())
}

#[tauri::command]
pub async fn spotify_seek(app: AppHandle, s: State<'_, AppState>, ms: u64) -> Res<()> {
    s.spotify.client.seek(ms).await?;
    refresh_soon(&app, &s);
    Ok(())
}

#[tauri::command]
pub async fn spotify_volume(s: State<'_, AppState>, percent: u32) -> Res<()> {
    Ok(s.spotify.client.volume(percent).await?)
}

#[tauri::command]
pub async fn spotify_shuffle(app: AppHandle, s: State<'_, AppState>, on: bool) -> Res<()> {
    s.spotify.client.shuffle(on).await?;
    refresh_soon(&app, &s);
    Ok(())
}

#[tauri::command]
pub async fn spotify_repeat(app: AppHandle, s: State<'_, AppState>, mode: String) -> Res<()> {
    if !matches!(mode.as_str(), "off" | "track" | "context") {
        return Err(CmdError { kind: "api", message: format!("unknown repeat mode {mode}") });
    }
    s.spotify.client.repeat(&mode).await?;
    refresh_soon(&app, &s);
    Ok(())
}

/// Move playback to a device and remember it as the preferred one.
#[tauri::command]
pub async fn spotify_transfer(app: AppHandle, s: State<'_, AppState>, device_id: String, play: bool) -> Res<()> {
    s.spotify.client.transfer(&device_id, play).await?;
    s.settings.lock().unwrap().services.spotify.device_id = Some(device_id);
    let _ = s.save_settings();
    refresh_soon(&app, &s);
    Ok(())
}

#[tauri::command]
pub async fn spotify_add_to_queue(s: State<'_, AppState>, uri: String) -> Res<()> {
    if !uri.starts_with("spotify:track:") && !uri.starts_with("spotify:episode:") {
        return Err(CmdError { kind: "api", message: "Only tracks and episodes can be queued.".into() });
    }
    Ok(s.spotify.client.add_to_queue(&uri, None).await?)
}

/// Open a link in the system browser / Spotify app. Only known service hosts are allowed.
#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    const ALLOWED: &[&str] = &["https://open.spotify.com/", "https://developer.spotify.com/"];
    if !ALLOWED.iter().any(|p| url.starts_with(p)) {
        return Err("That link isn't allowed.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientIdInfo {
    /// A Client ID is built into this copy of the app (spotify.local.json).
    built_in: bool,
    /// A different Client ID was saved under Advanced and is used instead.
    overridden: bool,
}

#[tauri::command]
pub fn spotify_client_id_info(s: State<'_, AppState>) -> ClientIdInfo {
    let saved = s.settings.lock().unwrap().services.spotify.client_id.clone();
    ClientIdInfo {
        built_in: crate::sources::BUNDLED_SPOTIFY_CLIENT_ID.is_some(),
        overridden: saved.is_some_and(|v| !v.trim().is_empty()),
    }
}
