//! YouTube Music and Apple Music as their official web apps, each in its own
//! window and section.
//!
//! - No scraping and no injected scripts: the page is the service's own site.
//! - Isolated: each service gets its own WebView2 profile folder (cookies,
//!   storage), separate from Resonance and from each other.
//! - No access to Resonance: these windows load remote content and are in no
//!   capability, so they cannot call any Resonance command.
//! - Restricted: top-level navigation is limited to the service's own and
//!   sign-in domains; anything else opens in your normal browser.
//! - One source at a time: WebView2 reports when the page plays audio
//!   (`IsDocumentPlayingAudio`), and Resonance mutes the window (`IsMuted`)
//!   when another source starts. It cannot pause the page itself.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_opener::OpenerExt;
use url::Url;

use crate::sources::{Arbiter, SourceControl, SourceId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WebApp {
    YoutubeMusic,
    AppleMusic,
}

impl WebApp {
    pub const ALL: [WebApp; 2] = [Self::YoutubeMusic, Self::AppleMusic];

    pub fn source(self) -> SourceId {
        match self {
            Self::YoutubeMusic => SourceId::Youtube,
            Self::AppleMusic => SourceId::Apple,
        }
    }

    pub fn from_source(s: SourceId) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.source() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::YoutubeMusic => "webapp-youtube-music",
            Self::AppleMusic => "webapp-apple-music",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::YoutubeMusic => "YouTube Music",
            Self::AppleMusic => "Apple Music",
        }
    }

    pub fn home(self) -> &'static str {
        match self {
            Self::YoutubeMusic => "https://music.youtube.com/",
            Self::AppleMusic => "https://music.apple.com/",
        }
    }

    /// Domains (and their subdomains) the window may navigate to: the service and its sign-in pages.
    fn allowed_domains(self) -> &'static [&'static str] {
        match self {
            Self::YoutubeMusic => &["youtube.com", "google.com", "gstatic.com", "youtube-nocookie.com"],
            Self::AppleMusic => &["apple.com", "icloud.com", "mzstatic.com"],
        }
    }
}

/// Is a top-level navigation to `url` allowed inside this service's window?
pub fn navigation_allowed(app: WebApp, url: &Url) -> bool {
    if url.scheme() == "about" || url.scheme() == "blob" || url.scheme() == "data" {
        return true; // in-page frames/blank popups used by sign-in flows
    }
    if url.scheme() != "https" {
        return false;
    }
    let Some(host) = url.host_str() else { return false };
    let host = host.to_ascii_lowercase();
    let matches = |d: &str| host == d || host.ends_with(&format!(".{d}"));
    if app.allowed_domains().iter().any(|d| matches(d)) {
        return true;
    }
    // Google consent/sign-in pages may use a country domain (google.com.au, google.co.uk…).
    app == WebApp::YoutubeMusic && is_google_country_domain(&host)
}

fn is_google_country_domain(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    let Some(i) = labels.iter().position(|l| *l == "google") else { return false };
    let tail = &labels[i + 1..];
    match tail {
        [cc] => cc.len() == 2,               // google.de
        ["com" | "co", cc] => cc.len() == 2, // google.com.au, google.co.uk
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebAppState {
    pub open: bool,
    pub playing: bool,
    pub muted: bool,
}

pub struct WebApps {
    app: AppHandle,
    arbiter: Arc<Arbiter>,
    state: Mutex<HashMap<WebApp, WebAppState>>,
    data_root: PathBuf,
}

impl WebApps {
    pub fn new(app: AppHandle, arbiter: Arc<Arbiter>, data_root: PathBuf) -> Arc<Self> {
        let me = Arc::new(Self { app, arbiter: arbiter.clone(), state: Mutex::new(HashMap::new()), data_root });
        for w in WebApp::ALL {
            arbiter.register(w.source(), Arc::new(WebAppControl { apps: me.clone(), which: w }));
        }
        me
    }

    pub fn states(&self) -> HashMap<WebApp, WebAppState> {
        let s = self.state.lock().unwrap();
        WebApp::ALL.into_iter().map(|w| (w, s.get(&w).copied().unwrap_or_default())).collect()
    }

    fn update(&self, w: WebApp, f: impl FnOnce(&mut WebAppState)) -> WebAppState {
        let st = {
            let mut s = self.state.lock().unwrap();
            let e = s.entry(w).or_default();
            f(e);
            *e
        };
        let _ = self.app.emit("webapps://state", self.states());
        st
    }

    fn profile_dir(&self, w: WebApp) -> PathBuf {
        self.data_root.join(match w {
            WebApp::YoutubeMusic => "youtube-music",
            WebApp::AppleMusic => "apple-music",
        })
    }

    fn window(&self, w: WebApp) -> Option<WebviewWindow> {
        self.app.get_webview_window(w.label())
    }

    /// Open the service's window, or bring it to the front.
    pub fn open(self: &Arc<Self>, w: WebApp) -> Result<(), String> {
        if let Some(win) = self.window(w) {
            let _ = win.unminimize();
            let _ = win.show();
            return win.set_focus().map_err(|e| e.to_string());
        }
        let (nav_app, popup_app) = (self.app.clone(), self.app.clone());
        let win = WebviewWindowBuilder::new(&self.app, w.label(), WebviewUrl::External(w.home().parse().unwrap()))
            .title(format!("{} — Resonance", w.name()))
            .inner_size(1200.0, 820.0)
            .min_inner_size(640.0, 480.0)
            .data_directory(self.profile_dir(w))
            .on_navigation(move |url| {
                let ok = navigation_allowed(w, url);
                if !ok && url.scheme() == "https" {
                    // Not part of the service: open it in the normal browser instead.
                    let _ = nav_app.opener().open_url(url.as_str(), None::<&str>);
                }
                ok
            })
            .on_new_window(move |url, _| {
                if navigation_allowed(w, &url) {
                    tauri::webview::NewWindowResponse::Allow // e.g. Apple's sign-in popup
                } else {
                    let _ = popup_app.opener().open_url(url.as_str(), None::<&str>);
                    tauri::webview::NewWindowResponse::Deny
                }
            })
            .build()
            .map_err(|e| e.to_string())?;
        self.update(w, |s| *s = WebAppState { open: true, playing: false, muted: false });

        let me = self.clone();
        win.on_window_event(move |e| match e {
            // Coming back to the window means you want to hear it.
            WindowEvent::Focused(true) => {
                if me.states()[&w].muted {
                    me.set_muted(w, false);
                }
            }
            WindowEvent::Destroyed => {
                me.update(w, |s| *s = WebAppState::default());
            }
            _ => {}
        });
        self.watch_audio(w, &win);
        Ok(())
    }

    /// Mute/unmute the window. Unmuting something that's playing makes it the active source.
    pub fn set_muted(self: &Arc<Self>, w: WebApp, muted: bool) {
        if let Some(win) = self.window(w) {
            platform::set_muted(&win, muted);
        }
        let st = self.update(w, |s| s.muted = muted);
        if !muted && st.playing {
            self.activate(w);
        }
    }

    pub fn close(&self, w: WebApp) {
        if let Some(win) = self.window(w) {
            let _ = win.destroy();
        }
        self.update(w, |s| *s = WebAppState::default());
    }

    /// Sign out by deleting the service's isolated profile (cookies, storage).
    pub fn clear_data(&self, w: WebApp) -> Result<(), String> {
        self.close(w);
        let dir = self.profile_dir(w);
        // WebView2 may still hold files for a moment after the window closes.
        for _ in 0..20 {
            match std::fs::remove_dir_all(&dir) {
                Ok(()) => return Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(150)),
            }
        }
        Err("Couldn't remove the saved sign-in yet; close the window and try again.".into())
    }

    fn activate(&self, w: WebApp) {
        if self.arbiter.activate(w.source()) {
            let _ = self.app.emit("sources://changed", ());
        }
    }

    fn on_audio(self: &Arc<Self>, w: WebApp, playing: bool) {
        let st = self.update(w, |s| s.playing = playing);
        if playing && !st.muted {
            self.activate(w); // pauses local/Spotify, mutes the other web app
        }
    }

    fn watch_audio(self: &Arc<Self>, w: WebApp, win: &WebviewWindow) {
        let me = self.clone();
        platform::watch_audio(win, move |playing| me.on_audio(w, playing));
    }
}

/// Lets the arbiter silence a web app when another source starts.
struct WebAppControl {
    apps: Arc<WebApps>,
    which: WebApp,
}

impl SourceControl for WebAppControl {
    fn pause(&self) {
        let st = self.apps.states()[&self.which];
        if st.open && !st.muted {
            self.apps.set_muted(self.which, true);
        }
    }
}

#[cfg(windows)]
mod platform {
    use tauri::WebviewWindow;
    use webview2_com::IsDocumentPlayingAudioChangedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::{BOOL, Interface};

    fn core8(wv: &tauri::webview::PlatformWebview) -> Option<ICoreWebView2_8> {
        unsafe { wv.controller().CoreWebView2().ok()?.cast::<ICoreWebView2_8>().ok() }
    }

    pub fn set_muted(win: &WebviewWindow, muted: bool) {
        let _ = win.with_webview(move |wv| {
            if let Some(c) = core8(&wv) {
                unsafe {
                    let _ = c.SetIsMuted(muted);
                }
            }
        });
    }

    pub fn watch_audio(win: &WebviewWindow, on_change: impl Fn(bool) + Send + 'static) {
        let _ = win.with_webview(move |wv| {
            let Some(c) = core8(&wv) else {
                log::warn!("WebView2 is too old to report audio playback");
                return;
            };
            let handler = IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(s) = sender.and_then(|s| s.cast::<ICoreWebView2_8>().ok()) {
                    let mut playing = BOOL::default();
                    unsafe { s.IsDocumentPlayingAudio(&mut playing)? };
                    on_change(playing.as_bool());
                }
                Ok(())
            }));
            let mut token = 0i64;
            unsafe {
                let _ = c.add_IsDocumentPlayingAudioChanged(&handler, &mut token);
            }
        });
    }
}

#[cfg(not(windows))]
mod platform {
    use tauri::WebviewWindow;
    pub fn set_muted(_: &WebviewWindow, _: bool) {}
    pub fn watch_audio(_: &WebviewWindow, _: impl Fn(bool) + Send + 'static) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(app: WebApp, u: &str) -> bool {
        navigation_allowed(app, &Url::parse(u).unwrap())
    }

    #[test]
    fn youtube_music_window_stays_on_youtube_and_google_sign_in() {
        let y = WebApp::YoutubeMusic;
        assert!(ok(y, "https://music.youtube.com/watch?v=x"));
        assert!(ok(y, "https://accounts.google.com/ServiceLogin"));
        assert!(ok(y, "https://consent.youtube.com/m"));
        assert!(ok(y, "https://www.google.com.au/"));
        assert!(ok(y, "https://consent.google.co.uk/"));
        assert!(!ok(y, "https://music.apple.com/"), "never another service");
        assert!(!ok(y, "https://evil-google.com/"));
        assert!(!ok(y, "https://google.com.evil.net/"));
        assert!(!ok(y, "http://music.youtube.com/"), "https only");
    }

    #[test]
    fn apple_music_window_stays_on_apple_and_sign_in() {
        let a = WebApp::AppleMusic;
        assert!(ok(a, "https://music.apple.com/us/browse"));
        assert!(ok(a, "https://idmsa.apple.com/appleauth/auth/signin"));
        assert!(ok(a, "https://authorize.music.apple.com/woa"));
        assert!(!ok(a, "https://music.youtube.com/"));
        assert!(!ok(a, "https://apple.com.phish.io/"));
        assert!(!ok(a, "https://www.google.com/"));
    }

    #[test]
    fn country_domain_matcher_is_strict() {
        assert!(is_google_country_domain("google.de"));
        assert!(is_google_country_domain("www.google.com.au"));
        assert!(!is_google_country_domain("google.example"));
        assert!(!is_google_country_domain("google.com.evil.net"));
        assert!(!is_google_country_domain("notgoogle.com.au"));
    }

    #[test]
    fn each_service_maps_to_its_own_source() {
        assert_eq!(WebApp::YoutubeMusic.source(), SourceId::Youtube);
        assert_eq!(WebApp::AppleMusic.source(), SourceId::Apple);
        assert_eq!(WebApp::from_source(SourceId::Spotify), None);
        assert_ne!(WebApp::YoutubeMusic.label(), WebApp::AppleMusic.label());
    }
}
