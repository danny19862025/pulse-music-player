//! YouTube Data API client tests against a fake Google server (no network, no account).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use mockito::{Matcher, Server};
use resonance_lib::secrets::{MemoryStore, SecretStore};
use resonance_lib::youtube::{ClientCreds, YouTube, YtError};

fn creds() -> Option<ClientCreds> {
    Some(ClientCreds { id: "cid.apps.googleusercontent.com".into(), secret: "csecret".into() })
}

fn client(server: &Server, secrets: Arc<MemoryStore>) -> YouTube {
    let u = server.url();
    YouTube::with_endpoints(secrets, creds(), &u, &format!("{u}/auth"), &format!("{u}/token"))
}

fn signed_in() -> Arc<MemoryStore> {
    let s = Arc::new(MemoryStore::default());
    s.set("youtube", "refresh_token", "R1").unwrap();
    s
}

async fn refresh_ok(server: &mut Server) -> mockito::Mock {
    server
        .mock("POST", "/token")
        .match_body(Matcher::AllOf(vec![
            Matcher::UrlEncoded("grant_type".into(), "refresh_token".into()),
            Matcher::UrlEncoded("refresh_token".into(), "R1".into()),
            Matcher::UrlEncoded("client_secret".into(), "csecret".into()),
        ]))
        .with_body(r#"{"access_token":"A","expires_in":3599,"token_type":"Bearer"}"#)
        .create_async()
        .await
}

#[tokio::test(flavor = "multi_thread")]
async fn google_sign_in_round_trip() {
    let mut server = Server::new_async().await;
    let token = server
        .mock("POST", "/token")
        .match_body(Matcher::AllOf(vec![
            Matcher::UrlEncoded("grant_type".into(), "authorization_code".into()),
            Matcher::UrlEncoded("code".into(), "G-CODE".into()),
            Matcher::UrlEncoded("client_id".into(), "cid.apps.googleusercontent.com".into()),
            Matcher::UrlEncoded("client_secret".into(), "csecret".into()),
            Matcher::Regex("code_verifier=".into()),
        ]))
        .with_body(r#"{"access_token":"A1","expires_in":3599,"refresh_token":"R1","token_type":"Bearer"}"#)
        .create_async()
        .await;
    let secrets = Arc::new(MemoryStore::default());
    let yt = client(&server, secrets.clone());
    yt.sign_in(|url| {
        let u = url::Url::parse(url).unwrap();
        let q: std::collections::HashMap<_, _> = u.query_pairs().into_owned().collect();
        assert_eq!(q["access_type"], "offline", "needed for a refresh token");
        assert_eq!(q["scope"], "https://www.googleapis.com/auth/youtube.readonly", "read-only access");
        assert_eq!(q["code_challenge_method"], "S256");
        let redirect = url::Url::parse(&q["redirect_uri"]).unwrap();
        assert_eq!(redirect.host_str(), Some("127.0.0.1"));
        let (port, state) = (redirect.port().unwrap(), q["state"].clone());
        std::thread::spawn(move || {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(s, "GET /?state={state}&code=G-CODE&scope=x HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut page = String::new();
            s.read_to_string(&mut page).unwrap();
        });
        Ok(())
    })
    .await
    .unwrap();
    token.assert_async().await;
    assert_eq!(secrets.get("youtube", "refresh_token").unwrap().as_deref(), Some("R1"));
}

#[tokio::test]
async fn playlists_and_items_with_durations() {
    let mut server = Server::new_async().await;
    refresh_ok(&mut server).await;
    server
        .mock("GET", "/playlists")
        .match_query(Matcher::AllOf(vec![Matcher::UrlEncoded("mine".into(), "true".into())]))
        .match_header("authorization", "Bearer A")
        .with_body(r#"{"items":[{"id":"PL1","snippet":{"title":"Techno","thumbnails":{"high":{"url":"t"}}},"contentDetails":{"itemCount":2}}],"nextPageToken":"NEXT"}"#)
        .create_async()
        .await;
    server
        .mock("GET", "/playlistItems")
        .match_query(Matcher::UrlEncoded("playlistId".into(), "PL1".into()))
        .with_body(r#"{"items":[{"contentDetails":{"videoId":"v1"}},{"contentDetails":{"videoId":"gone"}},{"contentDetails":{"videoId":"v2"}}]}"#)
        .create_async()
        .await;
    server
        .mock("GET", "/videos")
        .match_query(Matcher::UrlEncoded("id".into(), "v1,gone,v2".into()))
        .with_body(r#"{"items":[{"id":"v2","snippet":{"title":"B","channelTitle":"X"},"contentDetails":{"duration":"PT1M"}},{"id":"v1","snippet":{"title":"A","channelTitle":"Y - Topic"},"contentDetails":{"duration":"PT3M5S"}}]}"#)
        .create_async()
        .await;
    let yt = client(&server, signed_in());
    let p = yt.playlists(None).await.unwrap();
    assert_eq!((p.items[0].id.as_str(), p.items[0].count, p.next.as_deref()), ("PL1", 2, Some("NEXT")));
    let items = yt.playlist_items("PL1", None).await.unwrap().items;
    let got: Vec<_> = items.iter().map(|v| (v.id.as_str(), v.channel.as_str(), v.duration)).collect();
    assert_eq!(got, [("v1", "Y", 185), ("v2", "X", 60)], "playlist order kept, deleted video skipped");
}

#[tokio::test]
async fn quota_and_expired_sign_in_are_reported_clearly() {
    let mut server = Server::new_async().await;
    refresh_ok(&mut server).await;
    server
        .mock("GET", "/search")
        .match_query(Matcher::Any)
        .with_status(403)
        .with_body(r#"{"error":{"code":403,"message":"quota","errors":[{"reason":"quotaExceeded"}]}}"#)
        .create_async()
        .await;
    let yt = client(&server, signed_in());
    assert_eq!(yt.search("x", None).await.unwrap_err(), YtError::QuotaExceeded);

    let mut server2 = Server::new_async().await;
    server2.mock("POST", "/token").with_status(400).with_body(r#"{"error":"invalid_grant"}"#).create_async().await;
    let secrets = signed_in();
    let yt2 = client(&server2, secrets.clone());
    assert_eq!(yt2.me().await.unwrap_err(), YtError::NeedsReauth);
    assert!(!secrets.exists("youtube", "refresh_token"));
}

#[tokio::test]
async fn search_asks_for_embeddable_music_videos() {
    let mut server = Server::new_async().await;
    refresh_ok(&mut server).await;
    let search = server
        .mock("GET", "/search")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("q".into(), "daft punk".into()),
            Matcher::UrlEncoded("videoCategoryId".into(), "10".into()),
            Matcher::UrlEncoded("videoEmbeddable".into(), "true".into()),
            Matcher::UrlEncoded("type".into(), "video".into()),
        ]))
        .with_body(r#"{"items":[{"id":{"kind":"youtube#video","videoId":"v9"}}]}"#)
        .create_async()
        .await;
    server
        .mock("GET", "/videos")
        .match_query(Matcher::UrlEncoded("id".into(), "v9".into()))
        .with_body(
            r#"{"items":[{"id":"v9","snippet":{"title":"One More Time"},"contentDetails":{"duration":"PT5M20S"}}]}"#,
        )
        .create_async()
        .await;
    let r = client(&server, signed_in()).search("daft punk", None).await.unwrap();
    search.assert_async().await;
    assert_eq!(r.items[0].title, "One More Time");
}

#[tokio::test]
async fn needs_client_credentials() {
    let server = Server::new_async().await;
    let u = server.url();
    let yt = YouTube::with_endpoints(Arc::new(MemoryStore::default()), None, &u, &u, &u);
    assert!(!yt.is_configured());
    assert_eq!(yt.sign_in(|_| Ok(())).await.unwrap_err(), YtError::NotConfigured);
}
