//! Jellyfin client. Sign-in exchanges your password for an access token once;
//! only the token is stored (OS credential store) and it's sent in a header,
//! never in URLs.

use std::time::Duration;

use serde_json::{Value, json};

use super::{AlbumSort, Res, SAlbum, SArtist, SPlaylist, SSong, ServerError};
use crate::audio::http_stream::RemoteSpec;

pub struct Jellyfin {
    http: reqwest::Client,
    base: String,
    device_id: String,
    token: String,
    user_id: String,
}

fn auth_header(device_id: &str, token: Option<&str>) -> String {
    let mut h = format!(
        r#"MediaBrowser Client="Resonance", Device="Windows PC", DeviceId="{device_id}", Version="{}""#,
        env!("CARGO_PKG_VERSION")
    );
    if let Some(t) = token {
        h.push_str(&format!(r#", Token="{t}""#));
    }
    h
}

/// Jellyfin durations are in 100-nanosecond ticks.
fn ticks_to_ms(v: &Value) -> u64 {
    v.as_u64().map_or(0, |t| t / 10_000)
}

impl Jellyfin {
    /// Exchange username + password for a token. Returns (token, user id).
    pub async fn sign_in(base: &str, device_id: &str, user: &str, password: &str) -> Res<(String, String)> {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(20)).build().expect("http client");
        let resp = http
            .post(format!("{}/Users/AuthenticateByName", base.trim_end_matches('/')))
            .header("Authorization", auth_header(device_id, None))
            .json(&json!({ "Username": user, "Pw": password }))
            .send()
            .await
            .map_err(|e| ServerError::Network(e.to_string()))?;
        match resp.status().as_u16() {
            200 => {}
            401 | 403 => return Err(ServerError::BadLogin),
            404 => return Err(ServerError::Api("that address isn't a Jellyfin server".into())),
            s => return Err(ServerError::Api(format!("sign-in failed ({s})"))),
        }
        let body: Value = resp.json().await.map_err(|e| ServerError::Network(e.to_string()))?;
        let token = body["AccessToken"].as_str().ok_or_else(|| ServerError::Api("no token returned".into()))?;
        let uid = body["User"]["Id"].as_str().ok_or_else(|| ServerError::Api("no user returned".into()))?;
        Ok((token.into(), uid.into()))
    }

    pub fn new(base: &str, device_id: &str, token: &str, user_id: &str) -> Self {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(20)).build().expect("http client");
        Self { http, base: base.trim_end_matches('/').into(), device_id: device_id.into(), token: token.into(), user_id: user_id.into() }
    }

    async fn get(&self, path: &str, query: &[(&str, String)]) -> Res<Value> {
        let resp = self
            .http
            .get(format!("{}{path}", self.base))
            .header("Authorization", auth_header(&self.device_id, Some(&self.token)))
            .query(query)
            .send()
            .await
            .map_err(|e| ServerError::Network(e.to_string()))?;
        match resp.status().as_u16() {
            200 => resp.json().await.map_err(|e| ServerError::Network(e.to_string())),
            401 => Err(ServerError::NeedsReauth),
            s => Err(ServerError::Api(format!("request failed ({s})"))),
        }
    }

    fn items(&self) -> String {
        format!("/Users/{}/Items", self.user_id)
    }

    pub async fn albums(&self, sort: AlbumSort, offset: u32, size: u32) -> Res<Vec<SAlbum>> {
        let (by, order) = match sort {
            AlbumSort::Name => ("SortName", "Ascending"),
            AlbumSort::Newest => ("DateCreated", "Descending"),
            AlbumSort::Random => ("Random", "Ascending"),
        };
        let r = self
            .get(
                &self.items(),
                &[
                    ("IncludeItemTypes", "MusicAlbum".into()),
                    ("Recursive", "true".into()),
                    ("SortBy", by.into()),
                    ("SortOrder", order.into()),
                    ("StartIndex", offset.to_string()),
                    ("Limit", size.min(500).to_string()),
                    ("Fields", "ChildCount,ProductionYear".into()),
                ],
            )
            .await?;
        Ok(arr(&r["Items"]).iter().map(album).collect())
    }

    pub async fn album(&self, id: &str) -> Res<(SAlbum, Vec<SSong>)> {
        let a = self.get(&format!("{}/{id}", self.items()), &[]).await?;
        let r = self
            .get(
                &self.items(),
                &[
                    ("ParentId", id.into()),
                    ("IncludeItemTypes", "Audio".into()),
                    ("SortBy", "ParentIndexNumber,IndexNumber,SortName".into()),
                    ("Fields", "MediaSources".into()),
                ],
            )
            .await?;
        Ok((album(&a), arr(&r["Items"]).iter().map(song).collect()))
    }

    pub async fn artists(&self) -> Res<Vec<SArtist>> {
        let r = self.get("/Artists/AlbumArtists", &[("UserId", self.user_id.clone()), ("SortBy", "SortName".into())]).await?;
        Ok(arr(&r["Items"]).iter().map(artist).collect())
    }

    pub async fn artist_albums(&self, id: &str) -> Res<Vec<SAlbum>> {
        let r = self
            .get(
                &self.items(),
                &[
                    ("IncludeItemTypes", "MusicAlbum".into()),
                    ("Recursive", "true".into()),
                    ("AlbumArtistIds", id.into()),
                    ("SortBy", "ProductionYear,SortName".into()),
                    ("Fields", "ChildCount,ProductionYear".into()),
                ],
            )
            .await?;
        Ok(arr(&r["Items"]).iter().map(album).collect())
    }

    pub async fn search(&self, q: &str) -> Res<(Vec<SArtist>, Vec<SAlbum>, Vec<SSong>)> {
        let r = self
            .get(
                &self.items(),
                &[
                    ("searchTerm", q.into()),
                    ("IncludeItemTypes", "Audio,MusicAlbum,MusicArtist".into()),
                    ("Recursive", "true".into()),
                    ("Limit", "100".into()),
                    ("Fields", "MediaSources,ChildCount,ProductionYear".into()),
                ],
            )
            .await?;
        let items = arr(&r["Items"]);
        let of = |t: &'static str| items.iter().filter(|i| i["Type"] == t).collect::<Vec<_>>();
        Ok((
            of("MusicArtist").into_iter().map(artist).collect(),
            of("MusicAlbum").into_iter().map(album).collect(),
            of("Audio").into_iter().map(song).collect(),
        ))
    }

    pub async fn playlists(&self) -> Res<Vec<SPlaylist>> {
        let r = self
            .get(
                &self.items(),
                &[("IncludeItemTypes", "Playlist".into()), ("Recursive", "true".into()), ("Fields", "ChildCount".into())],
            )
            .await?;
        Ok(arr(&r["Items"])
            .iter()
            .filter(|p| p["MediaType"].as_str().is_none_or(|m| m == "Audio"))
            .map(|p| SPlaylist {
                id: str_of(&p["Id"]),
                name: str_of(&p["Name"]),
                track_count: p["ChildCount"].as_u64().unwrap_or(0) as u32,
                duration_ms: ticks_to_ms(&p["RunTimeTicks"]),
                cover: p["ImageTags"]["Primary"].as_str().map(|_| str_of(&p["Id"])),
            })
            .collect())
    }

    pub async fn playlist(&self, id: &str) -> Res<Vec<SSong>> {
        let r = self.get(&format!("/Playlists/{id}/Items"), &[("UserId", self.user_id.clone()), ("Fields", "MediaSources".into())]).await?;
        Ok(arr(&r["Items"]).iter().map(song).collect())
    }

    pub async fn cover(&self, id: &str, size: u32) -> Res<(Vec<u8>, String)> {
        let resp = self
            .http
            .get(format!("{}/Items/{id}/Images/Primary", self.base))
            .header("Authorization", auth_header(&self.device_id, Some(&self.token)))
            .query(&[("maxWidth", size.to_string()), ("quality", "90".into())])
            .send()
            .await
            .map_err(|e| ServerError::Network(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(ServerError::Api("no cover".into()));
        }
        let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("image/jpeg").to_string();
        Ok((resp.bytes().await.map_err(|e| ServerError::Network(e.to_string()))?.to_vec(), ct))
    }

    /// The original file (static=true: no transcoding).
    pub fn stream(&self, song: &SSong) -> RemoteSpec {
        RemoteSpec {
            url: format!("{}/Audio/{}/stream?static=true", self.base, song.id),
            headers: vec![("Authorization".into(), auth_header(&self.device_id, Some(&self.token)))],
            ext: song.suffix.clone(),
        }
    }
}

fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

fn str_of(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn album(a: &Value) -> SAlbum {
    SAlbum {
        id: str_of(&a["Id"]),
        title: str_of(&a["Name"]),
        artist: a["AlbumArtist"].as_str().map(str::to_string).unwrap_or_else(|| {
            arr(&a["AlbumArtists"]).first().map(|x| str_of(&x["Name"])).unwrap_or_default()
        }),
        year: a["ProductionYear"].as_i64().map(|y| y as i32),
        cover: a["ImageTags"]["Primary"].as_str().map(|_| str_of(&a["Id"])),
        track_count: a["ChildCount"].as_u64().unwrap_or(0) as u32,
        duration_ms: ticks_to_ms(&a["RunTimeTicks"]),
    }
}

fn artist(a: &Value) -> SArtist {
    SArtist {
        id: str_of(&a["Id"]),
        name: str_of(&a["Name"]),
        album_count: a["AlbumCount"].as_u64().unwrap_or(0) as u32,
        cover: a["ImageTags"]["Primary"].as_str().map(|_| str_of(&a["Id"])),
    }
}

fn song(x: &Value) -> SSong {
    let src = arr(&x["MediaSources"]).into_iter().next().unwrap_or(Value::Null);
    let stream = arr(&src["MediaStreams"]).into_iter().find(|m| m["Type"] == "Audio").unwrap_or(Value::Null);
    let artists = arr(&x["Artists"]).iter().filter_map(|a| a.as_str().map(str::to_string)).collect::<Vec<_>>().join(", ");
    SSong {
        id: str_of(&x["Id"]),
        title: str_of(&x["Name"]),
        artist: if artists.is_empty() { str_of(&x["AlbumArtist"]) } else { artists },
        album_artist: str_of(&x["AlbumArtist"]),
        album: str_of(&x["Album"]),
        track_no: x["IndexNumber"].as_u64().map(|n| n as u32),
        disc_no: x["ParentIndexNumber"].as_u64().map(|n| n as u32),
        year: x["ProductionYear"].as_i64().map(|y| y as i32),
        duration_ms: ticks_to_ms(&x["RunTimeTicks"]),
        suffix: src["Container"].as_str().map(|c| c.split(',').next().unwrap_or(c).to_string()),
        bit_depth: stream["BitDepth"].as_u64().map(|b| b as u8),
        sample_rate: stream["SampleRate"].as_u64().map(|r| r as u32),
        // Cover comes from the album when the song has none of its own.
        cover: if x["ImageTags"]["Primary"].is_string() { Some(str_of(&x["Id"])) } else { x["AlbumId"].as_str().map(str::to_string) },
        // Jellyfin reports a single normalisation gain (dB) per track.
        rg_track_gain: x["NormalizationGain"].as_f64().map(|g| g as f32),
        rg_track_peak: None,
        rg_album_gain: None,
        rg_album_peak: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_goes_in_a_header_not_the_url() {
        let j = Jellyfin::new("http://nas:8096", "dev-1", "tok123", "u1");
        let s = j.stream(&SSong { id: "abc".into(), suffix: Some("flac".into()), ..Default::default() });
        assert_eq!(s.url, "http://nas:8096/Audio/abc/stream?static=true");
        assert!(!s.url.contains("tok123"));
        assert!(s.headers[0].1.contains(r#"Token="tok123""#));
    }

    #[test]
    fn maps_songs_with_ticks_streams_and_album_cover() {
        let v: Value = serde_json::from_str(
            r#"{"Id":"s1","Name":"Song","Artists":["A","B"],"AlbumArtist":"A","Album":"Al","AlbumId":"al1","IndexNumber":3,
                "RunTimeTicks":1850000000,"NormalizationGain":-7.5,
                "MediaSources":[{"Container":"flac","MediaStreams":[{"Type":"Video"},{"Type":"Audio","BitDepth":24,"SampleRate":96000}]}]}"#,
        )
        .unwrap();
        let s = song(&v);
        assert_eq!((s.artist.as_str(), s.duration_ms, s.track_no), ("A, B", 185_000, Some(3)));
        assert_eq!((s.suffix.as_deref(), s.bit_depth, s.sample_rate), (Some("flac"), Some(24), Some(96_000)));
        assert_eq!(s.cover.as_deref(), Some("al1"));
        assert_eq!(s.rg_track_gain, Some(-7.5));
    }
}
