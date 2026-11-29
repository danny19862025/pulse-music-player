//! Subsonic API client (Navidrome, Gonic, Airsonic…), JSON responses.
//! Auth: per-request salted token t = md5(password + salt); the password itself
//! is never sent. It's stored only in the OS credential store.

use std::time::Duration;

use md5::{Digest, Md5};
use serde_json::Value;

use super::{AlbumSort, Res, SAlbum, SArtist, SPlaylist, SSong, ServerError};
use crate::audio::http_stream::RemoteSpec;

const API_VERSION: &str = "1.16.1";
const CLIENT: &str = "Resonance";

pub struct Subsonic {
    http: reqwest::Client,
    base: String,
    user: String,
    password: String,
}

fn salt() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("OS random");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn token(password: &str, salt: &str) -> String {
    Md5::digest(format!("{password}{salt}").as_bytes()).iter().map(|x| format!("{x:02x}")).collect()
}

impl Subsonic {
    pub fn new(base: &str, user: &str, password: &str) -> Self {
        let http = reqwest::Client::builder().timeout(Duration::from_secs(20)).build().expect("http client");
        Self { http, base: base.trim_end_matches('/').into(), user: user.into(), password: password.into() }
    }

    fn auth(&self) -> Vec<(&'static str, String)> {
        let s = salt();
        vec![
            ("u", self.user.clone()),
            ("t", token(&self.password, &s)),
            ("s", s),
            ("v", API_VERSION.into()),
            ("c", CLIENT.into()),
            ("f", "json".into()),
        ]
    }

    fn url(&self, method: &str, extra: &[(&str, String)]) -> String {
        let mut u = url::Url::parse(&format!("{}/rest/{method}", self.base)).expect("valid base");
        {
            let mut q = u.query_pairs_mut();
            for (k, v) in self.auth().iter().chain(extra.iter()) {
                q.append_pair(k, v);
            }
        }
        u.into()
    }

    async fn call(&self, method: &str, extra: &[(&str, String)]) -> Res<Value> {
        let resp = self.http.get(self.url(method, extra)).send().await.map_err(|e| ServerError::Network(e.to_string()))?;
        let body: Value = resp.json().await.map_err(|e| ServerError::Network(format!("not a Subsonic server? ({e})")))?;
        let r = &body["subsonic-response"];
        if r["status"] == "ok" {
            return Ok(r.clone());
        }
        match r["error"]["code"].as_i64() {
            Some(40 | 41 | 44) => Err(ServerError::BadLogin),
            _ => Err(ServerError::Api(r["error"]["message"].as_str().unwrap_or("request failed").into())),
        }
    }

    /// Check the address and login.
    pub async fn ping(&self) -> Res<()> {
        self.call("ping", &[]).await.map(|_| ())
    }

    pub async fn albums(&self, sort: AlbumSort, offset: u32, size: u32) -> Res<Vec<SAlbum>> {
        let kind = match sort {
            AlbumSort::Name => "alphabeticalByName",
            AlbumSort::Newest => "newest",
            AlbumSort::Random => "random",
        };
        let r = self
            .call("getAlbumList2", &[("type", kind.into()), ("size", size.min(500).to_string()), ("offset", offset.to_string())])
            .await?;
        Ok(list(&r["albumList2"]["album"]).iter().map(album).collect())
    }

    pub async fn album(&self, id: &str) -> Res<(SAlbum, Vec<SSong>)> {
        let r = self.call("getAlbum", &[("id", id.into())]).await?;
        let a = &r["album"];
        Ok((album(a), list(&a["song"]).iter().map(song).collect()))
    }

    pub async fn artists(&self) -> Res<Vec<SArtist>> {
        let r = self.call("getArtists", &[]).await?;
        Ok(list(&r["artists"]["index"]).iter().flat_map(|i| list(&i["artist"])).map(|a| artist(&a)).collect())
    }

    pub async fn artist_albums(&self, id: &str) -> Res<Vec<SAlbum>> {
        let r = self.call("getArtist", &[("id", id.into())]).await?;
        Ok(list(&r["artist"]["album"]).iter().map(album).collect())
    }

    pub async fn search(&self, q: &str) -> Res<(Vec<SArtist>, Vec<SAlbum>, Vec<SSong>)> {
        let r = self
            .call("search3", &[("query", q.into()), ("artistCount", "20".into()), ("albumCount", "30".into()), ("songCount", "60".into())])
            .await?;
        let s = &r["searchResult3"];
        Ok((
            list(&s["artist"]).iter().map(artist).collect(),
            list(&s["album"]).iter().map(album).collect(),
            list(&s["song"]).iter().map(song).collect(),
        ))
    }

    pub async fn playlists(&self) -> Res<Vec<SPlaylist>> {
        let r = self.call("getPlaylists", &[]).await?;
        Ok(list(&r["playlists"]["playlist"])
            .iter()
            .map(|p| SPlaylist {
                id: s(&p["id"]),
                name: s(&p["name"]),
                track_count: p["songCount"].as_u64().unwrap_or(0) as u32,
                duration_ms: p["duration"].as_u64().unwrap_or(0) * 1000,
                cover: p["coverArt"].as_str().map(str::to_string),
            })
            .collect())
    }

    pub async fn playlist(&self, id: &str) -> Res<Vec<SSong>> {
        let r = self.call("getPlaylist", &[("id", id.into())]).await?;
        Ok(list(&r["playlist"]["entry"]).iter().map(song).collect())
    }

    pub async fn cover(&self, id: &str, size: u32) -> Res<(Vec<u8>, String)> {
        let resp = self
            .http
            .get(self.url("getCoverArt", &[("id", id.into()), ("size", size.to_string())]))
            .send()
            .await
            .map_err(|e| ServerError::Network(e.to_string()))?;
        let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("image/jpeg").to_string();
        if ct.contains("json") || !resp.status().is_success() {
            return Err(ServerError::Api("no cover".into()));
        }
        Ok((resp.bytes().await.map_err(|e| ServerError::Network(e.to_string()))?.to_vec(), ct))
    }

    /// The original file (format=raw: no transcoding, so bit-perfect output stays bit-perfect).
    pub fn stream(&self, song: &SSong) -> RemoteSpec {
        let mut extra = vec![("id", song.id.clone()), ("format", "raw".to_string())];
        extra.retain(|(_, v)| !v.is_empty());
        let mut u = url::Url::parse(&format!("{}/rest/stream", self.base)).expect("valid base");
        {
            let mut q = u.query_pairs_mut();
            for (k, v) in self.auth().iter().filter(|(k, _)| *k != "f").chain(extra.iter()) {
                q.append_pair(k, v);
            }
        }
        RemoteSpec { url: u.into(), headers: vec![], ext: song.suffix.clone() }
    }
}

fn list(v: &Value) -> Vec<Value> {
    match v {
        Value::Array(a) => a.clone(),
        Value::Null => vec![],
        other => vec![other.clone()], // some servers return a single object instead of a 1-item array
    }
}

fn s(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn album(a: &Value) -> SAlbum {
    SAlbum {
        id: s(&a["id"]),
        title: a["name"].as_str().or(a["title"].as_str()).unwrap_or_default().to_string(),
        artist: s(&a["artist"]),
        year: a["year"].as_i64().map(|y| y as i32),
        cover: a["coverArt"].as_str().map(str::to_string),
        track_count: a["songCount"].as_u64().unwrap_or(0) as u32,
        duration_ms: a["duration"].as_u64().unwrap_or(0) * 1000,
    }
}

fn artist(a: &Value) -> SArtist {
    SArtist {
        id: s(&a["id"]),
        name: s(&a["name"]),
        album_count: a["albumCount"].as_u64().unwrap_or(0) as u32,
        cover: a["coverArt"].as_str().map(str::to_string),
    }
}

fn song(x: &Value) -> SSong {
    let rg = &x["replayGain"]; // OpenSubsonic extension
    let f = |v: &Value| v.as_f64().map(|n| n as f32);
    SSong {
        id: s(&x["id"]),
        title: s(&x["title"]),
        artist: s(&x["artist"]),
        album_artist: x["displayAlbumArtist"].as_str().or(x["albumArtist"].as_str()).unwrap_or_default().to_string(),
        album: s(&x["album"]),
        track_no: x["track"].as_u64().map(|n| n as u32),
        disc_no: x["discNumber"].as_u64().map(|n| n as u32),
        year: x["year"].as_i64().map(|y| y as i32),
        duration_ms: x["duration"].as_u64().unwrap_or(0) * 1000,
        suffix: x["suffix"].as_str().map(str::to_string),
        bit_depth: x["bitDepth"].as_u64().map(|b| b as u8),
        sample_rate: x["samplingRate"].as_u64().map(|r| r as u32),
        cover: x["coverArt"].as_str().map(str::to_string),
        rg_track_gain: f(&rg["trackGain"]),
        rg_track_peak: f(&rg["trackPeak"]),
        rg_album_gain: f(&rg["albumGain"]),
        rg_album_peak: f(&rg["albumPeak"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_matches_the_subsonic_spec_example() {
        // From the Subsonic API documentation: password "sesame", salt "c19b2d".
        assert_eq!(token("sesame", "c19b2d"), "26719a1196d2a940705a59634eb18eab");
    }

    #[test]
    fn password_never_appears_in_urls() {
        let c = Subsonic::new("http://nas:4533", "dan", "hunter2");
        let u = c.url("ping", &[]);
        assert!(!u.contains("hunter2"));
        assert!(u.contains("t=") && u.contains("s=") && u.contains("u=dan"));
        let st = c.stream(&SSong { id: "42".into(), suffix: Some("flac".into()), ..Default::default() });
        assert!(st.url.contains("format=raw") && st.url.contains("id=42") && !st.url.contains("hunter2"));
        assert_eq!(st.ext.as_deref(), Some("flac"));
    }
}
