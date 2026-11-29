//! Spotify client tests against a fake Spotify server (no network, no real account).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

use mockito::{Matcher, Server};
use resonance_lib::secrets::{MemoryStore, SecretStore};
use resonance_lib::spotify::{Spotify, SpotifyError};

fn client(server: &Server, secrets: Arc<MemoryStore>) -> Spotify {
    Spotify::with_endpoints(secrets, Some("my-client-id".into()), &server.url(), &server.url())
}

fn signed_in() -> Arc<MemoryStore> {
    let s = Arc::new(MemoryStore::default());
    s.set("spotify", "refresh_token", "R1").unwrap();
    s
}

async fn token_mock(server: &mut Server, grant: &str, access: &str, refresh: Option<&str>) -> mockito::Mock {
    let body = match refresh {
        Some(r) => format!(
            r#"{{"access_token":"{access}","token_type":"Bearer","expires_in":3600,"refresh_token":"{r}","scope":""}}"#
        ),
        None => format!(r#"{{"access_token":"{access}","token_type":"Bearer","expires_in":3600,"scope":""}}"#),
    };
    server
        .mock("POST", "/api/token")
        .match_body(Matcher::AllOf(vec![
            Matcher::UrlEncoded("grant_type".into(), grant.into()),
            Matcher::UrlEncoded("client_id".into(), "my-client-id".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(body)
        .create_async()
        .await
}

#[tokio::test(flavor = "multi_thread")]
async fn full_browser_sign_in_with_pkce_stores_tokens_only_in_the_credential_store() {
    let mut server = Server::new_async().await;
    let token = server
        .mock("POST", "/api/token")
        .match_body(Matcher::AllOf(vec![
            Matcher::UrlEncoded("grant_type".into(), "authorization_code".into()),
            Matcher::UrlEncoded("code".into(), "THE-CODE".into()),
            Matcher::UrlEncoded("redirect_uri".into(), "http://127.0.0.1:43821/callback".into()),
            Matcher::UrlEncoded("client_id".into(), "my-client-id".into()),
            // 43–128 unreserved chars; "~" is sent form-encoded as %7E.
            Matcher::Regex("code_verifier=([A-Za-z0-9._-]|%7E){43,128}(&|$)".into()),
        ]))
        .with_status(200)
        .with_body(r#"{"access_token":"A1","token_type":"Bearer","expires_in":3600,"refresh_token":"R1","scope":"x"}"#)
        .create_async()
        .await;
    let secrets = Arc::new(MemoryStore::default());
    let sp = client(&server, secrets.clone());

    // Play the part of the browser: the user approves, Spotify redirects back with the code.
    sp.sign_in(|url| {
        let u = url::Url::parse(url).unwrap();
        let q: std::collections::HashMap<_, _> = u.query_pairs().into_owned().collect();
        assert_eq!(q["client_id"], "my-client-id");
        assert_eq!(q["code_challenge_method"], "S256");
        assert!(q["scope"].contains("user-modify-playback-state"));
        let state = q["state"].clone();
        std::thread::spawn(move || {
            let mut s = TcpStream::connect(("127.0.0.1", 43821)).unwrap();
            write!(s, "GET /callback?code=THE-CODE&state={state} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut page = String::new();
            s.read_to_string(&mut page).unwrap();
            assert!(page.contains("signed in"));
        });
        Ok(())
    })
    .await
    .unwrap();

    token.assert_async().await;
    assert_eq!(secrets.get("spotify", "refresh_token").unwrap().as_deref(), Some("R1"));
    assert!(sp.is_connected());
}

#[tokio::test]
async fn refreshes_when_needed_and_keeps_rotated_refresh_tokens() {
    let mut server = Server::new_async().await;
    let refresh = token_mock(&mut server, "refresh_token", "A2", Some("R2")).await;
    let me = server
        .mock("GET", "/me")
        .match_header("authorization", "Bearer A2")
        .with_body(r#"{"id":"dan","display_name":"Dan"}"#)
        .create_async()
        .await;
    let secrets = signed_in();
    let sp = client(&server, secrets.clone());

    assert_eq!(sp.me().await.unwrap().display_name.as_deref(), Some("Dan"));
    assert_eq!(sp.me().await.unwrap().display_name.as_deref(), Some("Dan"));
    refresh.expect(1).assert_async().await; // token cached for the second call
    me.expect(2).assert_async().await;
    assert_eq!(secrets.get("spotify", "refresh_token").unwrap().as_deref(), Some("R2"), "rotated token saved");
}

#[tokio::test]
async fn keeps_the_old_refresh_token_when_none_is_returned() {
    let mut server = Server::new_async().await;
    token_mock(&mut server, "refresh_token", "A2", None).await;
    server.mock("GET", "/me").with_body("{}").create_async().await;
    let secrets = signed_in();
    client(&server, secrets.clone()).me().await.unwrap();
    assert_eq!(secrets.get("spotify", "refresh_token").unwrap().as_deref(), Some("R1"));
}

#[tokio::test]
async fn unauthorized_triggers_one_refresh_and_retry() {
    let mut server = Server::new_async().await;
    let refresh = token_mock(&mut server, "refresh_token", "A2", None).await;
    let first = server
        .mock("GET", "/me")
        .match_header("authorization", "Bearer A2")
        .with_status(401)
        .expect(1)
        .create_async()
        .await;
    let sp = client(&server, signed_in());
    // Both attempts get 401: the client must give up after one retry, not loop.
    let r = sp.me().await;
    assert!(matches!(r, Err(SpotifyError::Api(401, _))), "{r:?}");
    first.expect(2).assert_async().await;
    refresh.expect(2).assert_async().await;
}

#[tokio::test]
async fn expired_sign_in_disconnects_cleanly() {
    let mut server = Server::new_async().await;
    server
        .mock("POST", "/api/token")
        .with_status(400)
        .with_body(r#"{"error":"invalid_grant","error_description":"Refresh token revoked"}"#)
        .create_async()
        .await;
    let secrets = signed_in();
    let sp = client(&server, secrets.clone());
    assert_eq!(sp.me().await.unwrap_err(), SpotifyError::NeedsReauth);
    assert!(!secrets.exists("spotify", "refresh_token"), "dead token removed");
    assert_eq!(sp.me().await.unwrap_err(), SpotifyError::NotConnected);
}

#[tokio::test]
async fn maps_spotify_player_errors_and_rate_limits() {
    let mut server = Server::new_async().await;
    token_mock(&mut server, "refresh_token", "A", None).await;
    server
        .mock("PUT", "/me/player/pause")
        .with_status(404)
        .with_body(r#"{"error":{"status":404,"message":"Player command failed: No active device found","reason":"NO_ACTIVE_DEVICE"}}"#)
        .create_async()
        .await;
    server
        .mock("POST", "/me/player/next")
        .with_status(403)
        .with_body(r#"{"error":{"status":403,"message":"Player command failed: Premium required","reason":"PREMIUM_REQUIRED"}}"#)
        .create_async()
        .await;
    server
        .mock("GET", "/me/playlists")
        .match_query(Matcher::Any)
        .with_status(429)
        .with_header("retry-after", "7")
        .create_async()
        .await;
    let sp = client(&server, signed_in());
    assert_eq!(sp.pause().await.unwrap_err(), SpotifyError::NoActiveDevice);
    assert_eq!(sp.next().await.unwrap_err(), SpotifyError::PremiumRequired);
    assert_eq!(sp.playlists(0).await.unwrap_err(), SpotifyError::RateLimited(7));
}

#[tokio::test]
async fn reads_playlists_and_new_style_playlist_items() {
    let mut server = Server::new_async().await;
    token_mock(&mut server, "refresh_token", "A", None).await;
    server
        .mock("GET", "/me/playlists")
        .match_query(Matcher::AllOf(vec![Matcher::UrlEncoded("limit".into(), "50".into()), Matcher::UrlEncoded("offset".into(), "0".into())]))
        .with_body(r#"{"items":[{"id":"p1","name":"Road trip","uri":"spotify:playlist:p1","owner":{"id":"dan"},"items":{"total":2},"images":null}],"total":1,"offset":0,"limit":50}"#)
        .create_async()
        .await;
    server
        .mock("GET", "/playlists/p1/items")
        .match_query(Matcher::Any)
        .with_body(r#"{"items":[{"item":{"id":"t1","name":"Song","uri":"spotify:track:t1","duration_ms":1000,"type":"track","artists":[{"name":"Band"}]}}],"offset":0,"limit":50}"#)
        .create_async()
        .await;
    let sp = client(&server, signed_in());
    let pl = sp.playlists(0).await.unwrap();
    assert_eq!(pl.items[0].name, "Road trip");
    assert_eq!(pl.items[0].items.as_ref().unwrap().total, Some(2));
    let items = sp.playlist_items("p1", 0).await.unwrap();
    assert_eq!(items.items[0].item.as_ref().unwrap().artists[0].name, "Band");
}

#[tokio::test]
async fn sends_the_right_remote_control_requests() {
    let mut server = Server::new_async().await;
    token_mock(&mut server, "refresh_token", "A", None).await;
    let play = server
        .mock("PUT", "/me/player/play")
        .match_query(Matcher::UrlEncoded("device_id".into(), "pc".into()))
        .match_body(Matcher::Json(serde_json::json!({"context_uri":"spotify:album:x","offset":{"position":3}})))
        .with_status(204)
        .create_async()
        .await;
    let seek = server
        .mock("PUT", "/me/player/seek")
        .match_query(Matcher::UrlEncoded("position_ms".into(), "61000".into()))
        .with_status(204)
        .create_async()
        .await;
    let vol = server
        .mock("PUT", "/me/player/volume")
        .match_query(Matcher::UrlEncoded("volume_percent".into(), "100".into()))
        .with_status(204)
        .create_async()
        .await;
    let transfer = server
        .mock("PUT", "/me/player")
        .match_body(Matcher::Json(serde_json::json!({"device_ids":["phone"],"play":true})))
        .with_status(204)
        .create_async()
        .await;
    let nothing = server.mock("GET", "/me/player").with_status(204).create_async().await;

    let sp = client(&server, signed_in());
    sp.play(Some("pc"), Some("spotify:album:x"), None, Some(3)).await.unwrap();
    sp.seek(61_000).await.unwrap();
    sp.volume(150).await.unwrap(); // clamped to 100
    sp.transfer("phone", true).await.unwrap();
    assert_eq!(sp.playback().await.unwrap(), None, "204 = nothing playing");
    for m in [play, seek, vol, transfer, nothing] {
        m.assert_async().await;
    }
}

#[tokio::test]
async fn nothing_works_without_setup_or_sign_in() {
    let server = Server::new_async().await;
    let none = Spotify::with_endpoints(Arc::new(MemoryStore::default()), None, &server.url(), &server.url());
    assert_eq!(none.me().await.unwrap_err(), SpotifyError::NotConnected);
    let configured = client(&server, Arc::new(MemoryStore::default()));
    assert_eq!(configured.me().await.unwrap_err(), SpotifyError::NotConnected);
    assert!(!configured.is_connected());
}
