//! Spotify Web API objects (only the fields Resonance uses).
//! Every field is optional/defaulted: Spotify removed several fields for
//! Development Mode apps in 2026, and more may go; missing data must not break parsing.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Image {
    pub url: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExternalUrls {
    pub spotify: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtistRef {
    pub id: Option<String>,
    pub name: String,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Album {
    pub id: Option<String>,
    pub name: String,
    pub uri: Option<String>,
    pub images: Vec<Image>,
    pub artists: Vec<ArtistRef>,
    pub release_date: Option<String>,
    pub total_tracks: Option<u32>,
    pub external_urls: ExternalUrls,
    /// Present on `GET /albums/{id}`.
    pub tracks: Option<Paging<Track>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Track {
    pub id: Option<String>,
    pub name: String,
    pub uri: Option<String>,
    pub duration_ms: u64,
    pub artists: Vec<ArtistRef>,
    pub album: Option<Album>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub explicit: bool,
    pub is_local: bool,
    pub external_urls: ExternalUrls,
    /// "track" or "episode" (playlists and the queue can contain podcast episodes).
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Owner {
    pub id: Option<String>,
    pub display_name: Option<String>,
}

/// `{ href, total }` summary of a playlist's contents.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CountRef {
    pub total: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Playlist {
    pub id: Option<String>,
    pub name: String,
    pub uri: Option<String>,
    pub description: Option<String>,
    pub images: Option<Vec<Image>>,
    pub owner: Owner,
    pub collaborative: bool,
    pub external_urls: ExternalUrls,
    /// Renamed from `tracks` to `items` in Feb 2026; accept both.
    #[serde(alias = "tracks")]
    pub items: Option<CountRef>,
}

/// One playlist entry. Feb 2026 renamed the inner `track` to `item`; accept both.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaylistItem {
    #[serde(alias = "track")]
    pub item: Option<Track>,
    pub added_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedAlbum {
    pub album: Album,
    pub added_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedTrack {
    pub track: Track,
    pub added_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paging<T> {
    pub items: Vec<T>,
    pub total: Option<u32>,
    pub offset: u32,
    pub limit: u32,
    pub next: Option<String>,
}

impl<T> Default for Paging<T> {
    fn default() -> Self {
        Self { items: vec![], total: None, offset: 0, limit: 0, next: None }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Me {
    pub id: Option<String>,
    pub display_name: Option<String>,
    pub account_id: Option<String>,
    pub images: Vec<Image>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Device {
    pub id: Option<String>,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub is_active: bool,
    pub is_restricted: bool,
    pub volume_percent: Option<u32>,
    pub supports_volume: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Devices {
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Context {
    pub uri: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaybackState {
    pub device: Option<Device>,
    pub is_playing: bool,
    pub progress_ms: Option<u64>,
    pub shuffle_state: bool,
    /// "off" | "track" | "context"
    pub repeat_state: String,
    pub item: Option<Track>,
    pub context: Option<Context>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Queue {
    pub currently_playing: Option<Track>,
    pub queue: Vec<Track>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtistFull {
    pub id: Option<String>,
    pub name: String,
    pub uri: Option<String>,
    pub images: Vec<Image>,
    pub external_urls: ExternalUrls,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchResults {
    pub tracks: Option<Paging<Track>>,
    pub albums: Option<Paging<Album>>,
    pub artists: Option<Paging<ArtistFull>>,
    /// Spotify may return `null` entries in playlist search results.
    pub playlists: Option<Paging<Option<Playlist>>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub expires_in: u64,
    /// May be absent on refresh: keep using the old one then.
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub scope: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ApiErrorBody {
    pub error: ApiErrorInner,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ApiErrorInner {
    pub status: u16,
    pub message: String,
    pub reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlist_items_accept_old_and_new_field_names() {
        let new: PlaylistItem = serde_json::from_str(r#"{"item":{"name":"A","duration_ms":1}}"#).unwrap();
        let old: PlaylistItem = serde_json::from_str(r#"{"track":{"name":"A","duration_ms":1}}"#).unwrap();
        assert_eq!(new.item.unwrap().name, "A");
        assert_eq!(old.item.unwrap().name, "A");

        let p: Playlist = serde_json::from_str(r#"{"name":"P","tracks":{"total":3}}"#).unwrap();
        assert_eq!(p.items.unwrap().total, Some(3));
        let p: Playlist = serde_json::from_str(r#"{"name":"P","items":{"total":4}}"#).unwrap();
        assert_eq!(p.items.unwrap().total, Some(4));
    }

    #[test]
    fn removed_fields_and_nulls_do_not_break_parsing() {
        // No popularity/available_markets/product etc., null images, null search entries.
        let me: Me = serde_json::from_str(r#"{"id":"u","display_name":"Dan"}"#).unwrap();
        assert_eq!(me.display_name.as_deref(), Some("Dan"));
        let s: SearchResults = serde_json::from_str(
            r#"{"playlists":{"items":[null,{"name":"Mix","images":null}],"offset":0,"limit":10}}"#,
        )
        .unwrap();
        assert_eq!(s.playlists.unwrap().items.len(), 2);
    }
}
