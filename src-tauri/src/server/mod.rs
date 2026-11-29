//! "My server": your own Jellyfin or Subsonic-compatible server (Navidrome,
//! Gonic, Airsonic…). Browsing uses each server's documented API; audio is
//! streamed into Resonance's own engine (gapless, ReplayGain, EQ, bit-perfect).
//! Its queue and player are separate from the local library.

pub mod jellyfin;
pub mod subsonic;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use serde::{Deserialize, Serialize};

use crate::audio::http_stream::RemoteSpec;
use crate::library::{Track, TrackMeta};
use crate::player::Catalog;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ServerKind {
    Jellyfin,
    /// Navidrome, Gonic, Airsonic, Ampache (Subsonic API)…
    Subsonic,
}

#[derive(Debug, thiserror::Error, Clone, PartialEq, Serialize)]
pub enum ServerError {
    #[error("No server is set up yet.")]
    NotConfigured,
    #[error("Wrong username or password.")]
    BadLogin,
    #[error("Your sign-in to the server has expired. Please connect again.")]
    NeedsReauth,
    #[error("That address doesn't look like a server URL (e.g. http://192.168.1.10:4533).")]
    BadUrl,
    #[error("Couldn't reach the server: {0}")]
    Network(String),
    #[error("Server error: {0}")]
    Api(String),
}

pub type Res<T> = Result<T, ServerError>;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SAlbum {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub year: Option<i32>,
    pub cover: Option<String>,
    pub track_count: u32,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SArtist {
    pub id: String,
    pub name: String,
    pub album_count: u32,
    pub cover: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SPlaylist {
    pub id: String,
    pub name: String,
    pub track_count: u32,
    pub duration_ms: u64,
    pub cover: Option<String>,
}

/// A song as the server describes it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SSong {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album_artist: String,
    pub album: String,
    pub track_no: Option<u32>,
    pub disc_no: Option<u32>,
    pub year: Option<i32>,
    pub duration_ms: u64,
    /// File type, e.g. "flac", "mp3".
    pub suffix: Option<String>,
    pub bit_depth: Option<u8>,
    pub sample_rate: Option<u32>,
    pub cover: Option<String>,
    pub rg_track_gain: Option<f32>,
    pub rg_track_peak: Option<f32>,
    pub rg_album_gain: Option<f32>,
    pub rg_album_peak: Option<f32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SSearch {
    pub artists: Vec<SArtist>,
    pub albums: Vec<SAlbum>,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlbumSort {
    Name,
    Newest,
    Random,
}

/// Either kind of server client.
pub enum Client {
    Subsonic(subsonic::Subsonic),
    Jellyfin(jellyfin::Jellyfin),
}

impl Client {
    pub async fn albums(&self, sort: AlbumSort, offset: u32, size: u32) -> Res<Vec<SAlbum>> {
        match self {
            Client::Subsonic(c) => c.albums(sort, offset, size).await,
            Client::Jellyfin(c) => c.albums(sort, offset, size).await,
        }
    }
    pub async fn album(&self, id: &str) -> Res<(SAlbum, Vec<SSong>)> {
        match self {
            Client::Subsonic(c) => c.album(id).await,
            Client::Jellyfin(c) => c.album(id).await,
        }
    }
    pub async fn artists(&self) -> Res<Vec<SArtist>> {
        match self {
            Client::Subsonic(c) => c.artists().await,
            Client::Jellyfin(c) => c.artists().await,
        }
    }
    pub async fn artist_albums(&self, id: &str) -> Res<Vec<SAlbum>> {
        match self {
            Client::Subsonic(c) => c.artist_albums(id).await,
            Client::Jellyfin(c) => c.artist_albums(id).await,
        }
    }
    pub async fn search(&self, q: &str) -> Res<(Vec<SArtist>, Vec<SAlbum>, Vec<SSong>)> {
        match self {
            Client::Subsonic(c) => c.search(q).await,
            Client::Jellyfin(c) => c.search(q).await,
        }
    }
    pub async fn playlists(&self) -> Res<Vec<SPlaylist>> {
        match self {
            Client::Subsonic(c) => c.playlists().await,
            Client::Jellyfin(c) => c.playlists().await,
        }
    }
    pub async fn playlist(&self, id: &str) -> Res<Vec<SSong>> {
        match self {
            Client::Subsonic(c) => c.playlist(id).await,
            Client::Jellyfin(c) => c.playlist(id).await,
        }
    }
    pub async fn cover(&self, id: &str, size: u32) -> Res<(Vec<u8>, String)> {
        match self {
            Client::Subsonic(c) => c.cover(id, size).await,
            Client::Jellyfin(c) => c.cover(id, size).await,
        }
    }
    pub fn stream(&self, song: &SSong) -> RemoteSpec {
        match self {
            Client::Subsonic(c) => c.stream(song),
            Client::Jellyfin(c) => c.stream(song),
        }
    }
}

/// Build a client from saved settings plus the secret in the credential store
/// (None if anything is missing).
pub fn client_from(cfg: &crate::sources::ServerConfig, secrets: &dyn crate::secrets::SecretStore) -> Option<Client> {
    let (kind, url, user) = (cfg.kind?, cfg.url.as_deref()?, cfg.username.as_deref()?);
    match kind {
        ServerKind::Subsonic => {
            let pw = secrets.get("server", "password").ok().flatten()?;
            Some(Client::Subsonic(subsonic::Subsonic::new(url, user, &pw)))
        }
        ServerKind::Jellyfin => {
            let token = secrets.get("server", "token").ok().flatten()?;
            Some(Client::Jellyfin(jellyfin::Jellyfin::new(url, cfg.device_id.as_deref()?, &token, cfg.user_id.as_deref()?)))
        }
    }
}

/// Normalise and validate a server address ("192.168.1.10:4533" → "http://192.168.1.10:4533").
pub fn normalise_url(input: &str) -> Res<String> {
    let s = input.trim().trim_end_matches('/');
    let with_scheme = if s.contains("://") { s.to_string() } else { format!("http://{s}") };
    let u = url::Url::parse(&with_scheme).map_err(|_| ServerError::BadUrl)?;
    if !matches!(u.scheme(), "http" | "https") || u.host_str().is_none() {
        return Err(ServerError::BadUrl);
    }
    Ok(with_scheme)
}

/// True when a plain-http address would send credentials over the internet.
pub fn insecure_over_internet(url: &str) -> bool {
    let Ok(u) = url::Url::parse(url) else { return false };
    if u.scheme() != "http" {
        return false;
    }
    match u.host() {
        Some(url::Host::Ipv4(ip)) => !(ip.is_private() || ip.is_loopback() || ip.is_link_local()),
        Some(url::Host::Ipv6(ip)) => !ip.is_loopback(),
        Some(url::Host::Domain(d)) => !(d == "localhost" || d.ends_with(".local") || d.ends_with(".lan") || d.ends_with(".home.arpa")),
        None => false,
    }
}

/// Server songs the UI has seen, under stable numeric ids the player can queue.
pub struct ServerCatalog {
    client: RwLock<Option<Arc<Client>>>,
    songs: Mutex<HashMap<i64, SSong>>,
    ids: Mutex<HashMap<String, i64>>,
}

/// Server track ids start high so they can never be confused with local ones.
const ID_BASE: i64 = 1 << 40;

impl Default for ServerCatalog {
    fn default() -> Self {
        Self { client: RwLock::new(None), songs: Mutex::new(HashMap::new()), ids: Mutex::new(HashMap::new()) }
    }
}

impl ServerCatalog {
    pub fn set_client(&self, c: Option<Client>) {
        *self.client.write().unwrap() = c.map(Arc::new);
    }

    /// The current client (cloned out so callers can await without holding a lock).
    pub fn client(&self) -> Res<Arc<Client>> {
        self.client.read().unwrap().clone().ok_or(ServerError::NotConfigured)
    }

    pub fn is_connected(&self) -> bool {
        self.client.read().unwrap().is_some()
    }

    /// Register songs and return them as tracks (with stable ids) for the UI and queue.
    pub fn register(&self, songs: Vec<SSong>) -> Vec<Track> {
        let mut ids = self.ids.lock().unwrap();
        let mut map = self.songs.lock().unwrap();
        songs
            .into_iter()
            .map(|s| {
                let next = ID_BASE + ids.len() as i64;
                let id = *ids.entry(s.id.clone()).or_insert(next);
                let t = to_track(id, &s);
                map.insert(id, s);
                t
            })
            .collect()
    }
}

fn to_track(id: i64, s: &SSong) -> Track {
    Track {
        id,
        meta: TrackMeta {
            path: String::new(),
            title: s.title.clone(),
            artist: s.artist.clone(),
            album_artist: if s.album_artist.is_empty() { s.artist.clone() } else { s.album_artist.clone() },
            album: s.album.clone(),
            genre: None,
            year: s.year,
            track_no: s.track_no,
            disc_no: s.disc_no,
            duration_ms: s.duration_ms,
            sample_rate: s.sample_rate,
            bit_depth: s.bit_depth,
            channels: None,
            codec: s.suffix.as_deref().map(codec_label).unwrap_or("Unknown").to_string(),
            rg_track_gain: s.rg_track_gain,
            rg_track_peak: s.rg_track_peak,
            rg_album_gain: s.rg_album_gain,
            rg_album_peak: s.rg_album_peak,
            // "srv:<id>" tells the UI to load the cover through Resonance's image proxy.
            artwork: s.cover.as_ref().map(|c| format!("srv:{c}")),
            mtime: 0,
            size: 0,
        },
    }
}

fn codec_label(suffix: &str) -> &'static str {
    match suffix.to_ascii_lowercase().as_str() {
        "flac" => "FLAC",
        "mp3" => "MP3",
        "ogg" | "oga" => "Vorbis",
        "opus" => "Opus",
        "m4a" | "mp4" | "aac" | "alac" => "AAC/ALAC",
        "wav" => "WAV",
        "wv" => "WavPack",
        "ape" => "APE",
        "aif" | "aiff" => "AIFF",
        _ => "Unknown",
    }
}

impl Catalog for ServerCatalog {
    fn track(&self, id: i64) -> Option<Track> {
        self.songs.lock().unwrap().get(&id).map(|s| to_track(id, s))
    }
    fn remote(&self, track: &Track) -> Option<RemoteSpec> {
        let song = self.songs.lock().unwrap().get(&track.id).cloned()?;
        self.client.read().unwrap().as_ref().map(|c| c.stream(&song))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_are_normalised_and_validated() {
        assert_eq!(normalise_url("192.168.1.10:4533").unwrap(), "http://192.168.1.10:4533");
        assert_eq!(normalise_url(" https://music.example.com/ ").unwrap(), "https://music.example.com");
        assert_eq!(normalise_url("ftp://x").unwrap_err(), ServerError::BadUrl);
        assert_eq!(normalise_url("").unwrap_err(), ServerError::BadUrl);
    }

    #[test]
    fn warns_about_plain_http_only_over_the_internet() {
        assert!(!insecure_over_internet("http://192.168.1.10:4533"));
        assert!(!insecure_over_internet("http://localhost:8096"));
        assert!(!insecure_over_internet("http://nas.local:4533"));
        assert!(!insecure_over_internet("https://music.example.com"));
        assert!(insecure_over_internet("http://music.example.com"));
        assert!(insecure_over_internet("http://203.0.113.5"));
    }

    #[test]
    fn catalog_gives_stable_ids_that_never_clash_with_local_ones() {
        let c = ServerCatalog::default();
        let a = c.register(vec![SSong { id: "x".into(), title: "A".into(), suffix: Some("flac".into()), cover: Some("al-1".into()), ..Default::default() }]);
        let b = c.register(vec![SSong { id: "x".into(), title: "A".into(), ..Default::default() }]);
        assert_eq!(a[0].id, b[0].id, "same server song, same id");
        assert!(a[0].id >= ID_BASE);
        assert_eq!(a[0].meta.codec, "FLAC");
        assert_eq!(a[0].meta.artwork.as_deref(), Some("srv:al-1"));
        assert!(c.track(a[0].id).is_some());
        assert!(c.remote(&a[0]).is_none(), "no client → nothing to stream");
    }
}
