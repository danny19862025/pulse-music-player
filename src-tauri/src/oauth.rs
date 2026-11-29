//! OAuth 2.0 Authorization Code + PKCE for a desktop app (RFC 7636, RFC 8252).
//!
//! The user signs in on the service's own page in their normal browser; we
//! never see their password. The browser is redirected to a one-shot listener
//! on 127.0.0.1, which checks `state` (CSRF protection) and hands back the
//! code. No client secret is used or stored.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use url::Url;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum OAuthError {
    #[error("port {0} is in use; close the app using it and try again")]
    PortBusy(u16),
    #[error("sign-in was cancelled or denied ({0})")]
    Denied(String),
    #[error("sign-in response didn't match this request (possible tampering); please try again")]
    StateMismatch,
    #[error("sign-in timed out")]
    Timeout,
    #[error("network error: {0}")]
    Io(String),
}

/// Unguessable URL-safe random string (`len` characters, from the OS CSPRNG).
pub fn random_token(len: usize) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut bytes = vec![0u8; len];
    getrandom::fill(&mut bytes).expect("OS random number generator");
    // 66 symbols: reject-free mapping via modulo has negligible bias for 8-bit input (≤ 0.4 %),
    // acceptable for PKCE verifiers/state; entropy stays far above the 256-bit RFC minimum at len ≥ 64.
    bytes.iter().map(|b| CHARS[*b as usize % CHARS.len()] as char).collect()
}

/// S256 code challenge for a verifier.
pub fn challenge_for(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Everything needed to finish a sign-in started with `authorize_url`.
#[derive(Debug, Clone)]
pub struct AuthRequest {
    pub url: Url,
    pub state: String,
    pub verifier: String,
    pub redirect_uri: String,
}

pub fn authorize_url(
    endpoint: &str,
    client_id: &str,
    redirect_uri: &str,
    scopes: &[&str],
    extra: &[(&str, &str)],
) -> AuthRequest {
    let verifier = random_token(96);
    let state = random_token(32);
    let mut url = Url::parse(endpoint).expect("valid authorize endpoint");
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("response_type", "code")
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("code_challenge_method", "S256")
            .append_pair("code_challenge", &challenge_for(&verifier))
            .append_pair("state", &state);
        if !scopes.is_empty() {
            q.append_pair("scope", &scopes.join(" "));
        }
        for (k, v) in extra {
            q.append_pair(k, v);
        }
    }
    AuthRequest { url, state, verifier, redirect_uri: redirect_uri.to_string() }
}

/// One-shot HTTP listener on 127.0.0.1 for the redirect.
pub struct Loopback {
    listener: TcpListener,
    port: u16,
}

impl Loopback {
    /// Bind 127.0.0.1:`port` (0 = any free port). Services that require an exact
    /// registered redirect URI need a fixed port.
    pub fn bind(port: u16) -> Result<Self, OAuthError> {
        let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|_| OAuthError::PortBusy(port))?;
        listener.set_nonblocking(true).map_err(|e| OAuthError::Io(e.to_string()))?;
        let port = listener.local_addr().map_err(|e| OAuthError::Io(e.to_string()))?.port();
        Ok(Self { listener, port })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn redirect_uri(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    /// Wait for the browser to hit `path`. Returns the authorization code.
    pub fn wait_for_code(&self, path: &str, expected_state: &str, timeout: Duration) -> Result<String, OAuthError> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if let Some(result) = handle(stream, path, expected_state) {
                        return result;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => return Err(OAuthError::Io(e.to_string())),
            }
        }
        Err(OAuthError::Timeout)
    }
}

/// Handle one request. `None` means "not the callback" (e.g. /favicon.ico): keep waiting.
fn handle(mut stream: TcpStream, path: &str, expected_state: &str) -> Option<Result<String, OAuthError>> {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).ok()?;
    let target = line.split_whitespace().nth(1)?;
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != path {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return None;
    }
    let param = |k: &str| url.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());

    let result = if let Some(err) = param("error") {
        Err(OAuthError::Denied(err))
    } else if param("state").as_deref() != Some(expected_state) {
        Err(OAuthError::StateMismatch)
    } else if let Some(code) = param("code") {
        Ok(code)
    } else {
        Err(OAuthError::Denied("no code returned".into()))
    };

    let (title, msg) = match &result {
        Ok(_) => ("Connected", "You're signed in. You can close this tab and return to Resonance."),
        Err(_) => ("Not connected", "Sign-in didn't complete. You can close this tab and try again in Resonance."),
    };
    let body = format!(
        "<!doctype html><meta charset=utf-8><title>Resonance — {title}</title>\
         <body style=\"font-family:Segoe UI,system-ui,sans-serif;background:#0d0e12;color:#ecedf1;display:grid;place-content:center;height:90vh;text-align:center\">\
         <h1 style=\"font-weight:600\">{title}</h1><p style=\"color:#8a8f9c\">{msg}</p></body>"
    );
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_matches_rfc7636_test_vector() {
        // RFC 7636 Appendix B
        assert_eq!(
            challenge_for("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn random_tokens_are_url_safe_and_unique() {
        let a = random_token(96);
        let b = random_token(96);
        assert_eq!(a.len(), 96);
        assert_ne!(a, b);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric() || "-._~".contains(c)));
    }

    #[test]
    fn authorize_url_carries_pkce_and_state() {
        let r =
            authorize_url("https://example.com/authorize", "cid", "http://127.0.0.1:43821/callback", &["a", "b"], &[]);
        let q: std::collections::HashMap<_, _> = r.url.query_pairs().into_owned().collect();
        assert_eq!(q["client_id"], "cid");
        assert_eq!(q["redirect_uri"], "http://127.0.0.1:43821/callback");
        assert_eq!(q["code_challenge"], challenge_for(&r.verifier));
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["state"], r.state);
        assert_eq!(q["scope"], "a b");
        assert!(!r.url.as_str().contains(&r.verifier), "the verifier never leaves the app");
    }

    fn browser_hit(port: u16, target: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        let mut out = String::new();
        std::io::Read::read_to_string(&mut s, &mut out).unwrap();
        out
    }

    fn run(targets: Vec<String>, state: &str) -> (Result<String, OAuthError>, Vec<String>) {
        let lb = Loopback::bind(0).unwrap();
        let port = lb.port();
        let pages = std::thread::spawn(move || targets.into_iter().map(|t| browser_hit(port, &t)).collect::<Vec<_>>());
        let r = lb.wait_for_code("/callback", state, Duration::from_secs(5));
        (r, pages.join().unwrap())
    }

    #[test]
    fn loopback_returns_code_and_ignores_other_paths() {
        let (r, pages) = run(vec!["/favicon.ico".into(), "/callback?code=XYZ&state=s1".into()], "s1");
        assert_eq!(r, Ok("XYZ".into()));
        assert!(pages[0].starts_with("HTTP/1.1 404"));
        assert!(pages[1].contains("You're signed in"));
    }

    #[test]
    fn loopback_rejects_wrong_state() {
        let (r, pages) = run(vec!["/callback?code=XYZ&state=evil".into()], "s1");
        assert_eq!(r, Err(OAuthError::StateMismatch));
        assert!(pages[0].contains("didn't complete"));
    }

    #[test]
    fn loopback_reports_denial() {
        let (r, _) = run(vec!["/callback?error=access_denied&state=s1".into()], "s1");
        assert_eq!(r, Err(OAuthError::Denied("access_denied".into())));
    }

    #[test]
    fn loopback_times_out() {
        let lb = Loopback::bind(0).unwrap();
        assert_eq!(lb.wait_for_code("/callback", "s", Duration::from_millis(200)), Err(OAuthError::Timeout));
    }

    #[test]
    fn busy_port_is_reported_clearly() {
        let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = held.local_addr().unwrap().port();
        assert_eq!(Loopback::bind(port).err(), Some(OAuthError::PortBusy(port)));
    }

    #[test]
    fn listener_only_accepts_local_connections() {
        let lb = Loopback::bind(0).unwrap();
        assert!(lb.listener.local_addr().unwrap().ip().is_loopback());
    }
}
