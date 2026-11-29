//! IPC commands for the YouTube section (official Data API; playback happens in
//! YouTube's official IFrame player in the UI). Separate from every other source.

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;

use crate::app::AppState;
use crate::sources::{self, SourceId};
use crate::youtube::{Page, Playlist, Video, YtError};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CmdError {
    kind: &'static str,
    message: String,
}

impl From<YtError> for CmdError {
    fn from(e: YtError) -> Self {
        let kind = match &e {
            YtError::NotConfigured => "notConfigured",
            YtError::NotConnected => "notConnected",
            YtError::NeedsReauth => "needsReauth",
            YtError::QuotaExceeded => "quota",
            YtError::Api(..) => "api",
            YtError::Network(_) => "network",
            YtError::SignIn(_) => "signIn",
        };
        Self { kind, message: e.to_string() }
    }
}

type Res<T> = Result<T, CmdError>;

#[tauri::command]
pub async fn youtube_sign_in(app: AppHandle, s: State<'_, AppState>) -> Res<()> {
    let opener = app.clone();
    s.youtube
        .sign_in(move |url| {
            opener.opener().open_url(url, None::<&str>).map_err(|e| format!("couldn't open your browser: {e}"))
        })
        .await?;
    let _ = app.emit("sources://changed", ());
    Ok(())
}

#[tauri::command]
pub async fn youtube_disconnect(app: AppHandle, s: State<'_, AppState>) -> Res<()> {
    s.youtube.disconnect().await;
    let _ = app.emit("sources://changed", ());
    Ok(())
}

#[tauri::command]
pub async fn youtube_me(s: State<'_, AppState>) -> Res<Option<String>> {
    Ok(s.youtube.me().await?)
}

#[tauri::command]
pub async fn youtube_playlists(s: State<'_, AppState>, page: Option<String>) -> Res<Page<Playlist>> {
    Ok(s.youtube.playlists(page.as_deref()).await?)
}

#[tauri::command]
pub async fn youtube_playlist_items(s: State<'_, AppState>, id: String, page: Option<String>) -> Res<Page<Video>> {
    Ok(s.youtube.playlist_items(&id, page.as_deref()).await?)
}

#[tauri::command]
pub async fn youtube_liked(s: State<'_, AppState>, page: Option<String>) -> Res<Page<Video>> {
    Ok(s.youtube.liked(page.as_deref()).await?)
}

#[tauri::command]
pub async fn youtube_search(s: State<'_, AppState>, query: String, page: Option<String>) -> Res<Page<Video>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Page::default());
    }
    Ok(s.youtube.search(q, page.as_deref()).await?)
}

/// The UI's YouTube player started playing: make YouTube the active source
/// (pauses local/Spotify, mutes other web apps).
#[tauri::command]
pub fn youtube_playing(app: AppHandle, s: State<'_, AppState>) {
    if s.arbiter.activate(SourceId::Youtube) {
        let _ = app.emit("sources://changed", ());
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    built_in: bool,
    overridden: bool,
}

#[tauri::command]
pub fn youtube_client_info(s: State<'_, AppState>) -> ClientInfo {
    let id = s.settings.lock().unwrap().services.youtube.oauth_client_id.clone();
    ClientInfo {
        built_in: sources::BUNDLED_YT_CLIENT.is_some(),
        overridden: id.is_some_and(|v| !v.trim().is_empty()) && s.secrets.exists("youtube", "oauth_client_secret"),
    }
}

/// Use your own Google OAuth client instead of the built-in one (None = back to built-in).
/// The secret goes to the credential store only.
#[tauri::command]
pub async fn youtube_set_client(
    app: AppHandle,
    s: State<'_, AppState>,
    client_id: Option<String>,
    client_secret: Option<String>,
) -> Res<()> {
    match (client_id.map(|v| v.trim().to_string()), client_secret.map(|v| v.trim().to_string())) {
        (Some(id), Some(secret)) if !id.is_empty() && !secret.is_empty() => {
            if !id.ends_with(".apps.googleusercontent.com") {
                return Err(CmdError {
                    kind: "api",
                    message: "That doesn't look like a Google OAuth client ID (…apps.googleusercontent.com).".into(),
                });
            }
            s.secrets
                .set("youtube", "oauth_client_secret", &secret)
                .map_err(|e| CmdError { kind: "api", message: e.to_string() })?;
            s.settings.lock().unwrap().services.youtube.oauth_client_id = Some(id);
        }
        _ => {
            let _ = s.secrets.delete("youtube", "oauth_client_secret");
            s.settings.lock().unwrap().services.youtube.oauth_client_id = None;
        }
    }
    s.save_settings().map_err(|e| CmdError { kind: "api", message: e })?;
    // A sign-in belongs to one client: changing it signs you out.
    s.youtube.disconnect().await;
    let creds = sources::youtube_client(&s.settings.lock().unwrap().services, s.secrets.as_ref());
    s.youtube.set_creds(creds);
    let _ = app.emit("sources://changed", ());
    Ok(())
}
