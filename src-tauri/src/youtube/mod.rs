//! YouTube section: official YouTube Data API v3 for browsing/search, and
//! YouTube's official IFrame player (in the UI) for playback. Read-only scope.
//! Tokens and the OAuth client secret live only in the OS credential store.
//!
//! Note on Google "desktop app" OAuth clients: Google requires the client secret
//! in token requests but documents that, for installed apps, it is not treated
//! as confidential. We still never put it in code or Git (see youtube.local.json).

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::oauth::{self, Loopback};
use crate::secrets::SecretStore;

pub const SCOPES: &[&str] = &["https://www.googleapis.com/auth/youtube.readonly"];
const SRC: &str = "youtube";
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(300);
/// YouTube's "Music" video category.
const MUSIC_CATEGORY: &str = "10";

#[derive(Debug, thiserror::Error, Clone, PartialEq, Serialize)]
pub enum YtError {
    #[error("YouTube isn't set up yet: a Google OAuth client is needed.")]
    NotConfigured,
    #[error("You're not signed in to YouTube.")]
    NotConnected,
    #[error("Your Google sign-in has expired. Please sign in again.")]
    NeedsReauth,
    #[error(
        "Today's YouTube API quota is used up (resets at midnight Pacific time). Browsing your playlists may still work; search costs the most."
    )]
    QuotaExceeded,
    #[error("YouTube error {0}: {1}")]
    Api(u16, String),
    #[error("Couldn't reach YouTube: {0}")]
    Network(String),
    #[error("{0}")]
    SignIn(String),
}

type Res<T> = Result<T, YtError>;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientCreds {
    pub id: String,
    pub secret: String,
}

/// A playable YouTube video, flattened for the UI.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Video {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub thumbnail: Option<String>,
    /// Seconds (0 if unknown, e.g. live).
    pub duration: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub count: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

struct Token {
    access: String,
    expires: Instant,
}

pub struct YouTube {
    http: reqwest::Client,
    api: String,
    auth_url: String,
    token_url: String,
    secrets: Arc<dyn SecretStore>,
    creds: std::sync::Mutex<Option<ClientCreds>>,
    token: Mutex<Option<Token>>,
}

impl YouTube {
    pub fn new(secrets: Arc<dyn SecretStore>, creds: Option<ClientCreds>) -> Self {
        Self::with_endpoints(
            secrets,
            creds,
            "https://www.googleapis.com/youtube/v3",
            "https://accounts.google.com/o/oauth2/v2/auth",
            "https://oauth2.googleapis.com/token",
        )
    }

    pub fn with_endpoints(
        secrets: Arc<dyn SecretStore>,
        creds: Option<ClientCreds>,
        api: &str,
        auth: &str,
        token: &str,
    ) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(concat!("Resonance/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("http client");
        Self {
            http,
            api: api.trim_end_matches('/').into(),
            auth_url: auth.into(),
            token_url: token.into(),
            secrets,
            creds: std::sync::Mutex::new(creds.filter(|c| !c.id.trim().is_empty() && !c.secret.trim().is_empty())),
            token: Mutex::new(None),
        }
    }

    pub fn set_creds(&self, creds: Option<ClientCreds>) {
        *self.creds.lock().unwrap() = creds.filter(|c| !c.id.trim().is_empty() && !c.secret.trim().is_empty());
    }

    fn creds(&self) -> Res<ClientCreds> {
        self.creds.lock().unwrap().clone().ok_or(YtError::NotConfigured)
    }

    pub fn is_configured(&self) -> bool {
        self.creds.lock().unwrap().is_some()
    }

    pub fn is_connected(&self) -> bool {
        self.secrets.exists(SRC, "refresh_token")
    }

    pub async fn disconnect(&self) {
        *self.token.lock().await = None;
        let _ = self.secrets.delete_all(SRC, &["access_token", "refresh_token"]);
    }

    // ───────────── sign-in (Google OAuth for installed apps: loopback + PKCE) ─────────────

    pub async fn sign_in(&self, open_browser: impl FnOnce(&str) -> Result<(), String>) -> Res<()> {
        let c = self.creds()?;
        // Google allows any loopback port for desktop clients.
        let lb = Loopback::bind(0).map_err(|e| YtError::SignIn(e.to_string()))?;
        let redirect = lb.redirect_uri("/");
        let req = oauth::authorize_url(
            &self.auth_url,
            &c.id,
            &redirect,
            SCOPES,
            &[("access_type", "offline"), ("prompt", "consent")], // ensures a refresh token
        );
        open_browser(req.url.as_str()).map_err(YtError::SignIn)?;
        let state = req.state.clone();
        let code = tokio::task::spawn_blocking(move || lb.wait_for_code("/", &state, SIGN_IN_TIMEOUT))
            .await
            .map_err(|e| YtError::SignIn(e.to_string()))?
            .map_err(|e| YtError::SignIn(e.to_string()))?;
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect.as_str()),
            ("client_id", c.id.as_str()),
            ("client_secret", c.secret.as_str()),
            ("code_verifier", req.verifier.as_str()),
        ];
        let t = self.token_request(&form).await?;
        self.store(t).await
    }

    async fn token_request(&self, form: &[(&str, &str)]) -> Res<Value> {
        let resp =
            self.http.post(&self.token_url).form(form).send().await.map_err(|e| YtError::Network(e.to_string()))?;
        let status = resp.status();
        let body: Value = resp.json().await.unwrap_or(Value::Null);
        if status.is_success() {
            return Ok(body);
        }
        if body["error"] == "invalid_grant" {
            return Err(YtError::NeedsReauth);
        }
        let msg = body["error_description"].as_str().or(body["error"].as_str()).unwrap_or("token request failed");
        Err(YtError::Api(status.as_u16(), msg.to_string()))
    }

    async fn store(&self, t: Value) -> Res<()> {
        let access =
            t["access_token"].as_str().ok_or_else(|| YtError::SignIn("no access token returned".into()))?.to_string();
        if let Some(r) = t["refresh_token"].as_str() {
            self.secrets.set(SRC, "refresh_token", r).map_err(|e| YtError::SignIn(e.to_string()))?;
        }
        let secs = t["expires_in"].as_u64().unwrap_or(3600);
        *self.token.lock().await = Some(Token { access, expires: Instant::now() + Duration::from_secs(secs) });
        Ok(())
    }

    async fn access_token(&self, force: bool) -> Res<String> {
        if !force
            && let Some(t) =
                self.token.lock().await.as_ref().filter(|t| t.expires > Instant::now() + Duration::from_secs(60))
        {
            return Ok(t.access.clone());
        }
        let refresh = self.secrets.get(SRC, "refresh_token").ok().flatten().ok_or(YtError::NotConnected)?;
        let c = self.creds()?;
        let form = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
            ("client_id", c.id.as_str()),
            ("client_secret", c.secret.as_str()),
        ];
        match self.token_request(&form).await {
            Ok(t) => {
                self.store(t).await?;
                Ok(self.token.lock().await.as_ref().expect("stored").access.clone())
            }
            Err(YtError::NeedsReauth) => {
                self.disconnect().await;
                Err(YtError::NeedsReauth)
            }
            Err(e) => Err(e),
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Res<T> {
        let mut retried = false;
        loop {
            let token = self.access_token(retried).await?;
            let resp = self
                .http
                .get(format!("{}{path}", self.api))
                .bearer_auth(token)
                .query(query)
                .send()
                .await
                .map_err(|e| YtError::Network(e.to_string()))?;
            let status = resp.status();
            if status.as_u16() == 401 && !retried {
                retried = true;
                continue;
            }
            let body: Value = resp.json().await.map_err(|e| YtError::Network(e.to_string()))?;
            if status.is_success() {
                return serde_json::from_value(body)
                    .map_err(|e| YtError::Api(200, format!("unexpected response: {e}")));
            }
            let reason = body["error"]["errors"][0]["reason"].as_str().unwrap_or("");
            if matches!(reason, "quotaExceeded" | "dailyLimitExceeded" | "rateLimitExceeded") {
                return Err(YtError::QuotaExceeded);
            }
            let msg = body["error"]["message"].as_str().unwrap_or("request failed").to_string();
            return Err(YtError::Api(status.as_u16(), msg));
        }
    }

    fn page_q(page: Option<&str>) -> Vec<(&'static str, String)> {
        let mut q = vec![("maxResults", "50".to_string())];
        if let Some(p) = page.filter(|p| !p.is_empty()) {
            q.push(("pageToken", p.to_string()));
        }
        q
    }

    // ───────────── API ─────────────

    /// Your channel name (to show who's signed in). 1 quota unit.
    pub async fn me(&self) -> Res<Option<String>> {
        let r: ApiList<Resource> =
            self.get("/channels", &[("part", "snippet".into()), ("mine", "true".into())]).await?;
        Ok(r.items.into_iter().next().map(|c| c.snippet.title))
    }

    /// Your playlists (includes playlists made in YouTube Music). 1 unit per page.
    pub async fn playlists(&self, page: Option<&str>) -> Res<Page<Playlist>> {
        let mut q = Self::page_q(page);
        q.extend([("part", "snippet,contentDetails".to_string()), ("mine", "true".to_string())]);
        let r: ApiList<Resource> = self.get("/playlists", &q).await?;
        Ok(Page {
            items: r
                .items
                .into_iter()
                .map(|p| Playlist {
                    thumbnail: p.snippet.thumbnails.best(),
                    count: p.content_details.item_count.unwrap_or(0),
                    title: p.snippet.title,
                    id: p.id.as_str().unwrap_or_default().to_string(),
                })
                .collect(),
            next: r.next_page_token,
        })
    }

    /// Videos in a playlist, with durations. 2 units per page.
    pub async fn playlist_items(&self, id: &str, page: Option<&str>) -> Res<Page<Video>> {
        let mut q = Self::page_q(page);
        q.extend([("part", "snippet,contentDetails".to_string()), ("playlistId", id.to_string())]);
        let r: ApiList<Resource> = self.get("/playlistItems", &q).await?;
        let ids: Vec<String> = r.items.iter().filter_map(|i| i.content_details.video_id.clone()).collect();
        Ok(Page { items: self.videos(&ids).await?, next: r.next_page_token })
    }

    /// Videos you liked (liking a song in YouTube Music usually adds it here). 1 unit per page.
    pub async fn liked(&self, page: Option<&str>) -> Res<Page<Video>> {
        let mut q = Self::page_q(page);
        q.extend([("part", "snippet,contentDetails".to_string()), ("myRating", "like".to_string())]);
        let r: ApiList<Resource> = self.get("/videos", &q).await?;
        Ok(Page { items: r.items.into_iter().map(to_video).collect(), next: r.next_page_token })
    }

    /// Music search. Costs 100 units (+1 for durations): roughly 100 searches a day on the free quota.
    pub async fn search(&self, query: &str, page: Option<&str>) -> Res<Page<Video>> {
        let mut q = vec![
            ("part", "snippet".to_string()),
            ("type", "video".to_string()),
            ("videoCategoryId", MUSIC_CATEGORY.to_string()),
            ("videoEmbeddable", "true".to_string()),
            ("maxResults", "25".to_string()),
            ("q", query.to_string()),
        ];
        if let Some(p) = page.filter(|p| !p.is_empty()) {
            q.push(("pageToken", p.to_string()));
        }
        let r: ApiList<Resource> = self.get("/search", &q).await?;
        let ids: Vec<String> = r.items.iter().filter_map(|i| i.id["videoId"].as_str().map(str::to_string)).collect();
        Ok(Page { items: self.videos(&ids).await?, next: r.next_page_token })
    }

    /// Details (title, channel, duration) for up to 50 ids, in the given order. Skips private/deleted videos.
    async fn videos(&self, ids: &[String]) -> Res<Vec<Video>> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let r: ApiList<Resource> = self
            .get(
                "/videos",
                &[("part", "snippet,contentDetails".into()), ("id", ids.join(",")), ("maxResults", "50".into())],
            )
            .await?;
        let mut found: std::collections::HashMap<String, Video> =
            r.items.into_iter().map(to_video).map(|v| (v.id.clone(), v)).collect();
        Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
    }
}

fn to_video(r: Resource) -> Video {
    Video {
        id: r.id.as_str().unwrap_or_default().to_string(),
        thumbnail: r.snippet.thumbnails.best(),
        channel: r
            .snippet
            .video_owner_channel_title
            .or(r.snippet.channel_title)
            .unwrap_or_default()
            .trim_end_matches(" - Topic")
            .to_string(),
        title: r.snippet.title,
        duration: r.content_details.duration.as_deref().map(parse_iso8601_duration).unwrap_or(0),
    }
}

/// "PT1H2M3S" → 3723 seconds. Unknown parts are ignored.
pub fn parse_iso8601_duration(s: &str) -> u64 {
    let Some(t) = s.strip_prefix('P') else { return 0 };
    let (days, time) = t.split_once('T').unwrap_or((t, ""));
    let mut total = 0u64;
    let mut num = String::new();
    for c in days.chars() {
        if c.is_ascii_digit() {
            num.push(c);
        } else {
            if c == 'D' {
                total += num.parse::<u64>().unwrap_or(0) * 86_400;
            }
            num.clear();
        }
    }
    for c in time.chars() {
        if c.is_ascii_digit() {
            num.push(c);
        } else {
            let n: u64 = num.parse().unwrap_or(0);
            total += match c {
                'H' => n * 3600,
                'M' => n * 60,
                'S' => n,
                _ => 0,
            };
            num.clear();
        }
    }
    total
}

// ───────────── raw API shapes (lenient) ─────────────

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ApiList<T> {
    items: Vec<T>,
    next_page_token: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Resource {
    /// A string for most resources; `{ kind, videoId }` for search results.
    id: Value,
    snippet: Snippet,
    content_details: ContentDetails,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Snippet {
    title: String,
    channel_title: Option<String>,
    video_owner_channel_title: Option<String>,
    thumbnails: Thumbnails,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ContentDetails {
    duration: Option<String>,
    video_id: Option<String>,
    item_count: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Thumbnails {
    medium: Option<Thumb>,
    high: Option<Thumb>,
    standard: Option<Thumb>,
    default: Option<Thumb>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Thumb {
    url: String,
}

impl Thumbnails {
    fn best(self) -> Option<String> {
        self.high.or(self.standard).or(self.medium).or(self.default).map(|t| t.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_iso8601_durations() {
        assert_eq!(parse_iso8601_duration("PT3M33S"), 213);
        assert_eq!(parse_iso8601_duration("PT1H2M3S"), 3723);
        assert_eq!(parse_iso8601_duration("PT45S"), 45);
        assert_eq!(parse_iso8601_duration("P1DT1S"), 86_401);
        assert_eq!(parse_iso8601_duration("P0D"), 0); // live streams
        assert_eq!(parse_iso8601_duration("garbage"), 0);
    }

    #[test]
    fn topic_channel_suffix_is_trimmed() {
        let r: Resource = serde_json::from_str(
            r#"{"id":"abc","snippet":{"title":"Song","videoOwnerChannelTitle":"Band - Topic","thumbnails":{"medium":{"url":"m"},"high":{"url":"h"}}},"contentDetails":{"duration":"PT2M"}}"#,
        )
        .unwrap();
        let v = to_video(r);
        assert_eq!(
            (v.id.as_str(), v.channel.as_str(), v.thumbnail.as_deref(), v.duration),
            ("abc", "Band", Some("h"), 120)
        );
    }
}
