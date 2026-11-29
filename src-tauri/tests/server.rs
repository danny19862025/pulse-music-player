//! "My server" against fake Subsonic (Navidrome) and Jellyfin servers: sign-in,
//! browsing, credentials staying out of URLs and settings, and a server track
//! actually streaming through its own player.

mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use mockito::{Matcher, Server};
use resonance_lib::audio::output::{Output, OutputFactory, SampleConsumer, Shared, fill_from_ring};
use resonance_lib::audio::renderer::OutputFormat;
use resonance_lib::player::{Catalog, Notify, Player, Snapshot};
use resonance_lib::secrets::{MemoryStore, SecretStore};
use resonance_lib::server::jellyfin::Jellyfin;
use resonance_lib::server::subsonic::Subsonic;
use resonance_lib::server::{AlbumSort, Client, ServerCatalog, ServerError, ServerKind, client_from};
use resonance_lib::settings::{AudioSettings, Session};
use resonance_lib::sources::ServerConfig;

fn ok(body: &str) -> String {
    format!(r#"{{"subsonic-response":{{"status":"ok","version":"1.16.1"{}}}}}"#, if body.is_empty() { String::new() } else { format!(",{body}") })
}

/// Every Subsonic request must carry a salted token, never the password.
fn signed() -> Matcher {
    Matcher::AllOf(vec![
        Matcher::UrlEncoded("u".into(), "dan".into()),
        Matcher::Regex("t=[0-9a-f]{32}".into()),
        Matcher::Regex("s=[0-9a-f]+".into()),
        Matcher::UrlEncoded("c".into(), "Resonance".into()),
    ])
}

#[tokio::test(flavor = "multi_thread")]
async fn subsonic_login_browse_and_stream_urls() {
    let mut srv = Server::new_async().await;
    let ping = srv.mock("GET", "/rest/ping").match_query(signed()).with_body(ok("")).create_async().await;
    srv.mock("GET", "/rest/getAlbumList2")
        .match_query(Matcher::AllOf(vec![signed(), Matcher::UrlEncoded("type".into(), "newest".into())]))
        .with_body(ok(r#""albumList2":{"album":[{"id":"al-1","name":"Northern Lights","artist":"Aurora","year":2021,"coverArt":"al-1","songCount":2,"duration":400}]}"#))
        .create_async()
        .await;
    srv.mock("GET", "/rest/getAlbum")
        .match_query(Matcher::AllOf(vec![signed(), Matcher::UrlEncoded("id".into(), "al-1".into())]))
        .with_body(ok(r#""album":{"id":"al-1","name":"Northern Lights","artist":"Aurora","coverArt":"al-1","song":[
            {"id":"s1","title":"Glow","artist":"Aurora","album":"Northern Lights","track":1,"duration":200,"suffix":"flac","bitDepth":24,"samplingRate":96000,"coverArt":"al-1","replayGain":{"trackGain":-6.5}},
            {"id":"s2","title":"Drift","artist":"Aurora","album":"Northern Lights","track":2,"duration":200,"suffix":"mp3"}]}"#))
        .create_async()
        .await;

    let c = Subsonic::new(&srv.url(), "dan", "hunter2");
    c.ping().await.unwrap();
    ping.assert_async().await;

    let albums = c.albums(AlbumSort::Newest, 0, 50).await.unwrap();
    assert_eq!(albums.len(), 1);
    assert_eq!((albums[0].title.as_str(), albums[0].duration_ms), ("Northern Lights", 400_000));

    let (_, songs) = c.album("al-1").await.unwrap();
    let catalog = ServerCatalog::default();
    catalog.set_client(Some(Client::Subsonic(c)));
    let tracks = catalog.register(songs);
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].meta.codec, "FLAC");
    assert_eq!(tracks[0].meta.bit_depth, Some(24));
    assert_eq!(tracks[0].meta.rg_track_gain, Some(-6.5));
    assert_eq!(tracks[0].meta.artwork.as_deref(), Some("srv:al-1"));

    let spec = catalog.remote(&tracks[0]).expect("stream spec");
    assert!(spec.url.starts_with(&format!("{}/rest/stream?", srv.url())));
    assert!(spec.url.contains("id=s1") && spec.url.contains("format=raw"), "original file, no transcoding");
    assert!(!spec.url.contains("hunter2"), "password never in a URL");
    assert_eq!(spec.ext.as_deref(), Some("flac"));
}

#[tokio::test(flavor = "multi_thread")]
async fn subsonic_wrong_password_is_a_bad_login() {
    let mut srv = Server::new_async().await;
    srv.mock("GET", "/rest/ping")
        .match_query(Matcher::Any)
        .with_body(r#"{"subsonic-response":{"status":"failed","error":{"code":40,"message":"Wrong username or password"}}}"#)
        .create_async()
        .await;
    let err = Subsonic::new(&srv.url(), "dan", "nope").ping().await.unwrap_err();
    assert_eq!(err, ServerError::BadLogin);
}

#[tokio::test(flavor = "multi_thread")]
async fn jellyfin_signs_in_once_then_uses_the_token_header() {
    let mut srv = Server::new_async().await;
    let auth = srv
        .mock("POST", "/Users/AuthenticateByName")
        .match_header("authorization", Matcher::Regex(r#"^MediaBrowser Client="Resonance".*DeviceId="dev-1""#.into()))
        .match_body(Matcher::Json(serde_json::json!({ "Username": "dan", "Pw": "hunter2" })))
        .with_body(r#"{"AccessToken":"TOKEN-1","User":{"Id":"u1"}}"#)
        .create_async()
        .await;
    let items = srv
        .mock("GET", "/Users/u1/Items")
        .match_query(Matcher::UrlEncoded("IncludeItemTypes".into(), "MusicAlbum".into()))
        .match_header("authorization", Matcher::Regex(r#"Token="TOKEN-1""#.into()))
        .with_body(r#"{"Items":[{"Id":"a1","Name":"Quiet Rooms","AlbumArtist":"Mira","ProductionYear":2024,"ChildCount":3,"RunTimeTicks":6500000000,"ImageTags":{"Primary":"x"}}]}"#)
        .create_async()
        .await;

    let (token, uid) = Jellyfin::sign_in(&srv.url(), "dev-1", "dan", "hunter2").await.unwrap();
    assert_eq!((token.as_str(), uid.as_str()), ("TOKEN-1", "u1"));
    auth.assert_async().await;

    let c = Jellyfin::new(&srv.url(), "dev-1", &token, &uid);
    let albums = c.albums(AlbumSort::Newest, 0, 50).await.unwrap();
    items.assert_async().await;
    assert_eq!(albums[0].title, "Quiet Rooms");
    assert_eq!(albums[0].duration_ms, 650_000, "ticks are 100 ns");
}

#[tokio::test(flavor = "multi_thread")]
async fn jellyfin_bad_password_and_expired_token() {
    let mut srv = Server::new_async().await;
    srv.mock("POST", "/Users/AuthenticateByName").with_status(401).create_async().await;
    srv.mock("GET", "/Users/u1/Items").match_query(Matcher::Any).with_status(401).create_async().await;
    assert_eq!(Jellyfin::sign_in(&srv.url(), "d", "dan", "x").await.unwrap_err(), ServerError::BadLogin);
    let c = Jellyfin::new(&srv.url(), "d", "OLD", "u1");
    assert_eq!(c.albums(AlbumSort::Name, 0, 10).await.unwrap_err(), ServerError::NeedsReauth);
}

#[test]
fn client_is_built_only_from_settings_plus_the_credential_store() {
    let secrets = MemoryStore::default();
    let mut cfg = ServerConfig {
        kind: Some(ServerKind::Subsonic),
        url: Some("http://nas:4533".into()),
        username: Some("dan".into()),
        ..Default::default()
    };
    assert!(client_from(&cfg, &secrets).is_none(), "no password stored yet");
    secrets.set("server", "password", "hunter2").unwrap();
    assert!(matches!(client_from(&cfg, &secrets), Some(Client::Subsonic(_))));

    cfg.kind = Some(ServerKind::Jellyfin);
    secrets.set("server", "token", "T").unwrap();
    assert!(client_from(&cfg, &secrets).is_none(), "Jellyfin also needs its user and device ids");
    cfg.user_id = Some("u1".into());
    cfg.device_id = Some("d1".into());
    assert!(matches!(client_from(&cfg, &secrets), Some(Client::Jellyfin(_))));

    // The settings file never holds the password or token.
    let json = serde_json::to_string(&cfg).unwrap();
    assert!(!json.contains("hunter2") && !json.contains("\"T\""));
}

// ── end to end: a server track plays through the server's own player ──

struct FakeOut(Arc<AtomicBool>);
impl Output for FakeOut {
    fn format(&self) -> OutputFormat {
        OutputFormat { rate: 48_000, channels: 2 }
    }
    fn description(&self) -> String {
        "fake".into()
    }
}
impl Drop for FakeOut {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}
struct FakeFactory;
impl FakeFactory {
    fn spawn(mut ring: SampleConsumer, shared: Arc<Shared>) -> Box<dyn Output> {
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        std::thread::spawn(move || {
            let mut buf = vec![0.0f32; 48 * 10 * 2]; // 10x real time
            let mut gain = 1.0;
            while !s.load(Ordering::Relaxed) {
                fill_from_ring(&mut buf, 2, &mut ring, &shared, &mut gain);
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        Box::new(FakeOut(stop))
    }
}
impl OutputFactory for FakeFactory {
    fn open_shared(&mut self, _: Option<&str>, ring: SampleConsumer, shared: Arc<Shared>) -> Result<Box<dyn Output>, String> {
        Ok(Self::spawn(ring, shared))
    }
    fn open_exclusive(&mut self, _: Option<&str>, _: OutputFormat, ring: SampleConsumer, shared: Arc<Shared>) -> Result<Box<dyn Output>, String> {
        Ok(Self::spawn(ring, shared))
    }
}

struct Events(Mutex<mpsc::Sender<Snapshot>>, Arc<Mutex<Vec<String>>>);
impl Notify for Events {
    fn snapshot(&self, s: &Snapshot) {
        let _ = self.0.lock().unwrap().send(s.clone());
    }
    fn position(&self, _: f64) {}
    fn queue_changed(&self) {}
    fn error(&self, m: &str) {
        self.1.lock().unwrap().push(m.into());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn server_track_streams_through_its_own_player() {
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("tone.wav");
    common::write_sine_segment(&wav, 0, 44_100, 440.0, 44_100); // 1 s
    let bytes = std::fs::read(&wav).unwrap();

    let mut srv = Server::new_async().await;
    let stream = srv
        .mock("GET", "/rest/stream")
        .match_query(Matcher::AllOf(vec![signed(), Matcher::UrlEncoded("id".into(), "s1".into())]))
        .with_header("content-type", "audio/wav")
        .with_body(bytes)
        .create_async()
        .await;

    let catalog = Arc::new(ServerCatalog::default());
    catalog.set_client(Some(Client::Subsonic(Subsonic::new(&srv.url(), "dan", "hunter2"))));
    let tracks = catalog.register(vec![resonance_lib::server::SSong {
        id: "s1".into(),
        title: "Tone".into(),
        duration_ms: 1000,
        suffix: Some("wav".into()),
        ..Default::default()
    }]);

    let (tx, rx) = mpsc::channel();
    let errors = Arc::new(Mutex::new(Vec::new()));
    let player = Player::new(
        catalog.clone(),
        Arc::new(Events(Mutex::new(tx), errors.clone())),
        Box::new(FakeFactory),
        &AudioSettings::default(),
        1.0,
        Session::default(),
    );
    player.play_tracks(&[tracks[0].id], 0);

    // It plays, then reaches the end of the 1 s track (the fake device runs 10x fast).
    let deadline = Instant::now() + Duration::from_secs(10);
    let (mut played, mut ended) = (false, false);
    while Instant::now() < deadline && !ended {
        if let Ok(s) = rx.recv_timeout(Duration::from_millis(200)) {
            if s.state == resonance_lib::audio::engine::PlaybackState::Playing {
                assert_eq!(s.track.as_ref().map(|t| t.meta.title.as_str()), Some("Tone"));
                played = true;
            }
            ended = played && s.state == resonance_lib::audio::engine::PlaybackState::Stopped;
        }
    }
    assert!(errors.lock().unwrap().is_empty(), "errors: {:?}", errors.lock().unwrap());
    assert!(played && ended, "played={played} ended={ended}");
    stream.assert_async().await;
}
