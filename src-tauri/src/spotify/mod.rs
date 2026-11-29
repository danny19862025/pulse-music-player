//! Spotify section: official Web API only. Resonance browses your library and
//! *remote-controls* the Spotify app (Spotify Connect); it never receives,
//! decodes or records Spotify audio. Tokens live only in the OS credential store.

pub mod models;

use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::{Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::oauth::{self, Loopback};
use crate::secrets::SecretStore;
use models::*;

pub const REDIRECT_PORT: u16 = 43821;
pub const REDIRECT_PATH: &str = "/callback";
/// Read your library and playlists, see and control playback. Nothing that modifies your library.
pub const SCOPES: &[&str] = &[
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-currently-playing",
    "playlist-read-private",
    "playlist-read-collaborative",
    "user-library-read",
];
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(300);
const SRC: &str = "spotify";

#[derive(Debug, thiserror::Error, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "message", rename_all = "camelCase")]
pub enum SpotifyError {
    #[error("Spotify isn't set up yet: add your Client ID first.")]
    NotConfigured,
    #[error("You're not signed in to Spotify.")]
    NotConnected,
    #[error("Your Spotify sign-in has expired. Please connect again.")]
    NeedsReauth,
    #[error("No Spotify device is active. Open Spotify on this PC (or your phone/speaker) and try again.")]
    NoActiveDevice,
    #[error("Spotify Premium is required to control playback.")]
    PremiumRequired,
    #[error("Spotify is rate-limiting requests; try again in {0} s.")]
    RateLimited(u64),
    #[error("Spotify error {0}: {1}")]
    Api(u16, String),
    #[error("Couldn't reach Spotify: {0}")]
    Network(String),
    #[error("{0}")]
    SignIn(String),
}

type Res<T> = Result<T, SpotifyError>;

struct Token {
    access: String,
    expires: Instant,
}

pub struct Spotify {
    http: reqwest::Client,
    api: String,
    accounts: String,
    secrets: Arc<dyn SecretStore>,
    client_id: std::sync::Mutex<Option<String>>,
    token: Mutex<Option<Token>>,
}

impl Spotify {
    pub fn new(secrets: Arc<dyn SecretStore>, client_id: Option<String>) -> Self {
        Self::with_endpoints(secrets, client_id, "https://api.spotify.com/v1", "https://accounts.spotify.com")
    }

    /// Endpoints are injectable so tests can run against a fake server.
    pub fn with_endpoints(secrets: Arc<dyn SecretStore>, client_id: Option<String>, api: &str, accounts: &str) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(concat!("Resonance/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("http client");
        Self {
            http,
            api: api.trim_end_matches('/').into(),
            accounts: accounts.trim_end_matches('/').into(),
            secrets,
            client_id: std::sync::Mutex::new(client_id.filter(|c| !c.trim().is_empty())),
            token: Mutex::new(None),
        }
    }

    pub fn set_client_id(&self, id: Option<String>) {
        *self.client_id.lock().unwrap() = id.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    }

    fn client_id(&self) -> Res<String> {
        self.client_id.lock().unwrap().clone().ok_or(SpotifyError::NotConfigured)
    }

    pub fn is_connected(&self) -> bool {
        self.secrets.exists(SRC, "refresh_token")
    }

    pub async fn disconnect(&self) {
        *self.token.lock().await = None;
        let _ = self.secrets.delete_all(SRC, &["access_token", "refresh_token"]);
    }

    // ───────────── sign-in ─────────────

    /// Full sign-in: opens Spotify's login page with `open_browser`, waits for the redirect,
    /// exchanges the code and stores the tokens.
    pub async fn sign_in(&self, open_browser: impl FnOnce(&str) -> Result<(), String>) -> Res<()> {
        let client_id = self.client_id()?;
        // Bind before opening the browser so the redirect can't arrive first.
        let lb = Loopback::bind(REDIRECT_PORT).map_err(|e| SpotifyError::SignIn(e.to_string()))?;
        let redirect = lb.redirect_uri(REDIRECT_PATH);
        let req = oauth::authorize_url(&format!("{}/authorize", self.accounts), &client_id, &redirect, SCOPES, &[]);
        open_browser(req.url.as_str()).map_err(SpotifyError::SignIn)?;
        let state = req.state.clone();
        let code = tokio::task::spawn_blocking(move || lb.wait_for_code(REDIRECT_PATH, &state, SIGN_IN_TIMEOUT))
            .await
            .map_err(|e| SpotifyError::SignIn(e.to_string()))?
            .map_err(|e| SpotifyError::SignIn(e.to_string()))?;
        self.exchange_code(&code, &req.verifier, &req.redirect_uri).await
    }

    pub async fn exchange_code(&self, code: &str, verifier: &str, redirect_uri: &str) -> Res<()> {
        let client_id = self.client_id()?;
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("client_id", &client_id),
            ("code_verifier", verifier),
        ];
        let t = self.token_request(&form).await?;
        self.store_tokens(t).await
    }

    async fn token_request(&self, form: &[(&str, &str)]) -> Res<TokenResponse> {
        let resp = self
            .http
            .post(format!("{}/api/token", self.accounts))
            .form(form)
            .send()
            .await
            .map_err(|e| SpotifyError::Network(e.to_string()))?;
        if resp.status().is_success() {
            return resp.json().await.map_err(|e| SpotifyError::Network(e.to_string()));
        }
        let status = resp.status().as_u16();
        let body: Value = resp.json().await.unwrap_or(Value::Null);
        // An expired/revoked refresh token (6-month lifetime) means signing in again.
        if body["error"] == "invalid_grant" {
            return Err(SpotifyError::NeedsReauth);
        }
        let msg = body["error_description"].as_str().or(body["error"].as_str()).unwrap_or("token request failed");
        Err(SpotifyError::Api(status, msg.to_string()))
    }

    async fn store_tokens(&self, t: TokenResponse) -> Res<()> {
        let store = |k: &str, v: &str| self.secrets.set(SRC, k, v).map_err(|e| SpotifyError::SignIn(e.to_string()));
        if let Some(r) = &t.refresh_token {
            store("refresh_token", r)?; // may rotate: always keep the newest
        }
        store("access_token", &t.access_token)?;
        *self.token.lock().await =
            Some(Token { access: t.access_token, expires: Instant::now() + Duration::from_secs(t.expires_in) });
        Ok(())
    }

    /// A valid access token, refreshing it a minute before expiry.
    async fn access_token(&self, force_refresh: bool) -> Res<String> {
        let mut guard = self.token.lock().await;
        if !force_refresh
            && let Some(t) = guard.as_ref().filter(|t| t.expires > Instant::now() + Duration::from_secs(60))
        {
            return Ok(t.access.clone());
        }
        drop(guard);
        let refresh = self.secrets.get(SRC, "refresh_token").ok().flatten().ok_or(SpotifyError::NotConnected)?;
        let client_id = self.client_id()?;
        match self
            .token_request(&[("grant_type", "refresh_token"), ("refresh_token", &refresh), ("client_id", &client_id)])
            .await
        {
            Ok(t) => {
                self.store_tokens(t).await?;
                guard = self.token.lock().await;
                Ok(guard.as_ref().expect("just stored").access.clone())
            }
            Err(SpotifyError::NeedsReauth) => {
                self.disconnect().await;
                Err(SpotifyError::NeedsReauth)
            }
            Err(e) => Err(e),
        }
    }

    // ───────────── HTTP plumbing ─────────────

    async fn call(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<Value>,
    ) -> Res<Option<Value>> {
        let mut retried = false;
        loop {
            let token = self.access_token(retried).await?;
            let mut req =
                self.http.request(method.clone(), format!("{}{path}", self.api)).bearer_auth(&token).query(query);
            if let Some(b) = &body {
                req = req.json(b);
            } else if method == Method::PUT || method == Method::POST {
                req = req.header("Content-Length", "0");
            }
            let resp = req.send().await.map_err(|e| SpotifyError::Network(e.to_string()))?;
            let status = resp.status();
            if status == StatusCode::UNAUTHORIZED && !retried {
                retried = true; // token revoked/expired early: refresh once and retry
                continue;
            }
            if status == StatusCode::TOO_MANY_REQUESTS {
                let secs = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(5);
                return Err(SpotifyError::RateLimited(secs));
            }
            if status == StatusCode::NO_CONTENT || status == StatusCode::ACCEPTED {
                return Ok(None);
            }
            let text = resp.text().await.map_err(|e| SpotifyError::Network(e.to_string()))?;
            if status.is_success() {
                return Ok(if text.trim().is_empty() { None } else { serde_json::from_str(&text).ok() });
            }
            let err: ApiErrorBody = serde_json::from_str(&text).unwrap_or_default();
            return Err(match err.error.reason.as_deref() {
                Some("NO_ACTIVE_DEVICE") => SpotifyError::NoActiveDevice,
                Some("PREMIUM_REQUIRED") => SpotifyError::PremiumRequired,
                _ if status == StatusCode::NOT_FOUND && path.starts_with("/me/player") => SpotifyError::NoActiveDevice,
                _ => SpotifyError::Api(
                    status.as_u16(),
                    if err.error.message.is_empty() { status.to_string() } else { err.error.message },
                ),
            });
        }
    }

    async fn get<T: DeserializeOwned + Default>(&self, path: &str, query: &[(&str, String)]) -> Res<T> {
        Ok(match self.call(Method::GET, path, query, None).await? {
            Some(v) => {
                serde_json::from_value(v).map_err(|e| SpotifyError::Api(200, format!("unexpected response: {e}")))?
            }
            None => T::default(),
        })
    }

    fn page(offset: u32, limit: u32) -> Vec<(&'static str, String)> {
        vec![("limit", limit.to_string()), ("offset", offset.to_string())]
    }

    // ───────────── library ─────────────

    pub async fn me(&self) -> Res<Me> {
        self.get("/me", &[]).await
    }

    pub async fn playlists(&self, offset: u32) -> Res<Paging<Playlist>> {
        self.get("/me/playlists", &Self::page(offset, 50)).await
    }

    pub async fn playlist(&self, id: &str) -> Res<Playlist> {
        self.get(&format!("/playlists/{}", enc(id)), &[]).await
    }

    /// Track list; Spotify only returns it for playlists you own or collaborate on.
    pub async fn playlist_items(&self, id: &str, offset: u32) -> Res<Paging<PlaylistItem>> {
        self.get(&format!("/playlists/{}/items", enc(id)), &Self::page(offset, 50)).await
    }

    pub async fn saved_albums(&self, offset: u32) -> Res<Paging<SavedAlbum>> {
        self.get("/me/albums", &Self::page(offset, 50)).await
    }

    pub async fn saved_tracks(&self, offset: u32) -> Res<Paging<SavedTrack>> {
        self.get("/me/tracks", &Self::page(offset, 50)).await
    }

    pub async fn album(&self, id: &str) -> Res<Album> {
        self.get(&format!("/albums/{}", enc(id)), &[]).await
    }

    pub async fn album_tracks(&self, id: &str, offset: u32) -> Res<Paging<Track>> {
        self.get(&format!("/albums/{}/tracks", enc(id)), &Self::page(offset, 50)).await
    }

    /// Development-mode apps get at most 10 results per type per request.
    pub async fn search(&self, q: &str, offset: u32) -> Res<SearchResults> {
        let mut query = Self::page(offset, 10);
        query.push(("q", q.to_string()));
        query.push(("type", "track,album,artist,playlist".into()));
        self.get("/search", &query).await
    }

    // ───────────── player (remote control) ─────────────

    pub async fn playback(&self) -> Res<Option<PlaybackState>> {
        Ok(self
            .call(Method::GET, "/me/player", &[], None)
            .await?
            .map(|v| serde_json::from_value(v).unwrap_or_default()))
    }

    pub async fn devices(&self) -> Res<Vec<Device>> {
        Ok(self.get::<Devices>("/me/player/devices", &[]).await?.devices)
    }

    pub async fn queue(&self) -> Res<Queue> {
        self.get("/me/player/queue", &[]).await
    }

    fn device_q(device: Option<&str>) -> Vec<(&'static str, String)> {
        device.map(|d| vec![("device_id", d.to_string())]).unwrap_or_default()
    }

    /// Play a context (album/playlist/artist URI) from `offset`, or a list of track URIs.
    pub async fn play(
        &self,
        device: Option<&str>,
        context_uri: Option<&str>,
        uris: Option<&[String]>,
        offset: Option<u32>,
    ) -> Res<()> {
        let mut body = json!({});
        if let Some(c) = context_uri {
            body["context_uri"] = json!(c);
        }
        if let Some(u) = uris {
            body["uris"] = json!(u);
        }
        if let Some(o) = offset {
            body["offset"] = json!({ "position": o });
        }
        self.call(Method::PUT, "/me/player/play", &Self::device_q(device), Some(body)).await.map(|_| ())
    }

    pub async fn resume(&self, device: Option<&str>) -> Res<()> {
        self.call(Method::PUT, "/me/player/play", &Self::device_q(device), None).await.map(|_| ())
    }

    pub async fn pause(&self) -> Res<()> {
        self.call(Method::PUT, "/me/player/pause", &[], None).await.map(|_| ())
    }

    pub async fn next(&self) -> Res<()> {
        self.call(Method::POST, "/me/player/next", &[], None).await.map(|_| ())
    }

    pub async fn previous(&self) -> Res<()> {
        self.call(Method::POST, "/me/player/previous", &[], None).await.map(|_| ())
    }

    pub async fn seek(&self, ms: u64) -> Res<()> {
        self.call(Method::PUT, "/me/player/seek", &[("position_ms", ms.to_string())], None).await.map(|_| ())
    }

    pub async fn volume(&self, percent: u32) -> Res<()> {
        self.call(Method::PUT, "/me/player/volume", &[("volume_percent", percent.min(100).to_string())], None)
            .await
            .map(|_| ())
    }

    pub async fn shuffle(&self, on: bool) -> Res<()> {
        self.call(Method::PUT, "/me/player/shuffle", &[("state", on.to_string())], None).await.map(|_| ())
    }

    /// `mode`: "off" | "track" | "context"
    pub async fn repeat(&self, mode: &str) -> Res<()> {
        self.call(Method::PUT, "/me/player/repeat", &[("state", mode.to_string())], None).await.map(|_| ())
    }

    pub async fn transfer(&self, device: &str, play: bool) -> Res<()> {
        self.call(Method::PUT, "/me/player", &[], Some(json!({ "device_ids": [device], "play": play })))
            .await
            .map(|_| ())
    }

    pub async fn add_to_queue(&self, uri: &str, device: Option<&str>) -> Res<()> {
        let mut q = Self::device_q(device);
        q.push(("uri", uri.to_string()));
        self.call(Method::POST, "/me/player/queue", &q, None).await.map(|_| ())
    }
}

/// Percent-encode an id for use in a path segment (ids are base62, but never trust input).
fn enc(id: &str) -> String {
    url::form_urlencoded::byte_serialize(id.as_bytes()).collect()
}

pub mod service;
