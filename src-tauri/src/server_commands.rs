//! IPC commands for "My server" (Jellyfin / Subsonic). Browsing goes to the
//! server; playback uses the separate server player (never the local queue).

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::app::AppState;
use crate::library::Track;
use crate::server::{self, AlbumSort, Client, SAlbum, SArtist, SPlaylist, SSearch, ServerError, ServerKind};
use crate::sources::{ServerConfig, SourceId};

#[derive(Debug, Serialize)]
pub struct CmdError {
    kind: &'static str,
    message: String,
}

impl From<ServerError> for CmdError {
    fn from(e: ServerError) -> Self {
        let kind = match &e {
            ServerError::NotConfigured => "notConfigured",
            ServerError::BadLogin => "badLogin",
            ServerError::NeedsReauth => "needsReauth",
            ServerError::BadUrl => "badUrl",
            ServerError::Network(_) => "network",
            ServerError::Api(_) => "api",
        };
        Self { kind, message: e.to_string() }
    }
}

fn other(message: impl std::fmt::Display) -> CmdError {
    CmdError { kind: "api", message: message.to_string() }
}

type Res<T> = Result<T, CmdError>;

/// A sign-in that expired: forget the token so the UI asks to connect again.
fn check<T>(app: &AppHandle, s: &State<'_, AppState>, r: Result<T, ServerError>) -> Res<T> {
    if matches!(r, Err(ServerError::NeedsReauth)) {
        let _ = s.secrets.delete("server", "token");
        s.server.set_client(None);
        let _ = app.emit("sources://changed", ());
    }
    Ok(r?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInfo {
    kind: Option<ServerKind>,
    url: Option<String>,
    username: Option<String>,
    connected: bool,
    /// Plain http to an internet address: the login travels unencrypted.
    insecure: bool,
}

#[tauri::command]
pub fn server_info(s: State<AppState>) -> ServerInfo {
    let cfg = s.settings.lock().unwrap().services.server.clone();
    ServerInfo {
        insecure: cfg.url.as_deref().is_some_and(server::insecure_over_internet),
        connected: s.server.is_connected(),
        kind: cfg.kind,
        url: cfg.url,
        username: cfg.username,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UrlCheck {
    url: String,
    insecure: bool,
}

/// Validate an address as the user types it (and say if it would be insecure).
#[tauri::command]
pub fn server_check_url(url: String) -> Res<UrlCheck> {
    let url = server::normalise_url(&url)?;
    Ok(UrlCheck { insecure: server::insecure_over_internet(&url), url })
}

/// Sign in. Subsonic keeps the password (it signs each request with a salted hash);
/// Jellyfin exchanges it for a token and the password is forgotten.
#[tauri::command]
pub async fn server_connect(
    app: AppHandle,
    s: State<'_, AppState>,
    kind: ServerKind,
    url: String,
    username: String,
    password: String,
    allow_insecure: bool,
) -> Res<ServerInfo> {
    let url = server::normalise_url(&url)?;
    if server::insecure_over_internet(&url) && !allow_insecure {
        return Err(CmdError {
            kind: "insecure",
            message: "This address uses plain http over the internet, so your password would be sent unencrypted. Use https, or confirm you want to continue.".into(),
        });
    }
    let username = username.trim().to_string();
    if username.is_empty() || password.is_empty() {
        return Err(other("Enter your username and password."));
    }
    let prev = s.settings.lock().unwrap().services.server.clone();
    let mut cfg = ServerConfig { kind: Some(kind), url: Some(url.clone()), username: Some(username.clone()), ..Default::default() };
    match kind {
        ServerKind::Subsonic => {
            server::subsonic::Subsonic::new(&url, &username, &password).ping().await?;
            s.secrets.delete("server", "token").map_err(other)?;
            s.secrets.set("server", "password", &password).map_err(other)?;
        }
        ServerKind::Jellyfin => {
            let device = prev.device_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            let (token, user_id) = server::jellyfin::Jellyfin::sign_in(&url, &device, &username, &password).await?;
            s.secrets.delete("server", "password").map_err(other)?;
            s.secrets.set("server", "token", &token).map_err(other)?;
            cfg.user_id = Some(user_id);
            cfg.device_id = Some(device);
        }
    }
    // A different server: its songs mean nothing to the old queue.
    if prev.url.as_deref() != Some(url.as_str()) {
        s.server_player.stop();
        s.server_player.queue_clear();
    }
    s.settings.lock().unwrap().services.server = cfg;
    s.save_settings().map_err(other)?;
    s.reconnect_server();
    let _ = app.emit("sources://changed", ());
    Ok(server_info(s))
}

/// Sign out and forget the server's credentials (the address is kept for next time).
#[tauri::command]
pub fn server_disconnect(app: AppHandle, s: State<AppState>) -> Res<()> {
    s.server_player.stop();
    s.server_player.queue_clear();
    s.secrets.delete_all(SourceId::Server.key(), SourceId::Server.secret_keys()).map_err(other)?;
    s.server.set_client(None);
    let _ = app.emit("sources://changed", ());
    Ok(())
}

fn client(s: &State<'_, AppState>) -> Res<std::sync::Arc<Client>> {
    Ok(s.server.client()?)
}

#[tauri::command]
pub async fn server_albums(app: AppHandle, s: State<'_, AppState>, sort: AlbumSort, offset: u32, size: u32) -> Res<Vec<SAlbum>> {
    let c = client(&s)?;
    check(&app, &s, c.albums(sort, offset, size).await)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumView {
    album: SAlbum,
    tracks: Vec<Track>,
}

#[tauri::command]
pub async fn server_album(app: AppHandle, s: State<'_, AppState>, id: String) -> Res<AlbumView> {
    let c = client(&s)?;
    let (album, songs) = check(&app, &s, c.album(&id).await)?;
    Ok(AlbumView { album, tracks: s.server.register(songs) })
}

#[tauri::command]
pub async fn server_artists(app: AppHandle, s: State<'_, AppState>) -> Res<Vec<SArtist>> {
    let c = client(&s)?;
    check(&app, &s, c.artists().await)
}

#[tauri::command]
pub async fn server_artist_albums(app: AppHandle, s: State<'_, AppState>, id: String) -> Res<Vec<SAlbum>> {
    let c = client(&s)?;
    check(&app, &s, c.artist_albums(&id).await)
}

#[tauri::command]
pub async fn server_search(app: AppHandle, s: State<'_, AppState>, query: String) -> Res<SSearch> {
    if query.trim().is_empty() {
        return Ok(SSearch::default());
    }
    let c = client(&s)?;
    let (artists, albums, songs) = check(&app, &s, c.search(query.trim()).await)?;
    Ok(SSearch { artists, albums, tracks: s.server.register(songs) })
}

#[tauri::command]
pub async fn server_playlists(app: AppHandle, s: State<'_, AppState>) -> Res<Vec<SPlaylist>> {
    let c = client(&s)?;
    check(&app, &s, c.playlists().await)
}

#[tauri::command]
pub async fn server_playlist(app: AppHandle, s: State<'_, AppState>, id: String) -> Res<Vec<Track>> {
    let c = client(&s)?;
    let songs = check(&app, &s, c.playlist(&id).await)?;
    Ok(s.server.register(songs))
}

/// Serves `srvimg://localhost/<cover id>?s=<px>` (http://srvimg.localhost/… on Windows):
/// cover art fetched through the signed-in client, so no credentials reach the web view.
pub fn image_protocol(app: &AppHandle, request: tauri::http::Request<Vec<u8>>, responder: tauri::UriSchemeResponder) {
    use tauri::Manager;
    let uri = request.uri();
    let id = percent_decode(uri.path().trim_start_matches('/'));
    let size = uri
        .query()
        .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("s=")))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(300)
        .clamp(32, 1200);
    let catalog = app.state::<AppState>().server.clone();
    tauri::async_runtime::spawn(async move {
        let res = match catalog.client() {
            Ok(c) if !id.is_empty() => c.cover(&id, size).await,
            Ok(_) => Err(ServerError::Api("no id".into())),
            Err(e) => Err(e),
        };
        let resp = match res {
            Ok((bytes, ct)) => tauri::http::Response::builder()
                .header("Content-Type", ct)
                .header("Cache-Control", "max-age=86400")
                .body(bytes),
            Err(_) => tauri::http::Response::builder().status(404).body(Vec::new()),
        };
        match resp {
            Ok(r) => responder.respond(r),
            Err(e) => log::warn!("cover response: {e}"),
        }
    });
}

fn percent_decode(s: &str) -> String {
    url::form_urlencoded::parse(format!("x={s}").as_bytes())
        .next()
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn cover_ids_are_decoded() {
        assert_eq!(super::percent_decode("al-12%3A3"), "al-12:3");
        assert_eq!(super::percent_decode("abc"), "abc");
    }
}
