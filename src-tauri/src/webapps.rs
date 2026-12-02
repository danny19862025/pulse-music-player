//! YouTube Music and Apple Music as their official web apps, each in its own
//! window and section.
//!
//! - No scraping and no injected scripts: the page is the service's own site.
//! - Isolated: each service gets its own WebView2 profile folder (cookies,
//!   storage), separate from Pulse and from each other.
//! - No access to Pulse: these windows load remote content and are in no
//!   capability, so they cannot call any Pulse command.
//! - Restricted: top-level navigation is limited to the service's own and
//!   sign-in domains; anything else opens in your normal browser.
//! - One source at a time: WebView2 reports when the page plays audio
//!   (`IsDocumentPlayingAudio`), and Pulse mutes the window (`IsMuted`)
//!   when another source starts. It cannot pause the page itself.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, Webview, WebviewBuilder, WebviewUrl};
use tauri_plugin_opener::OpenerExt;
use url::Url;

use crate::sources::{Arbiter, SourceControl, SourceId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WebApp {
    YoutubeMusic,
    AppleMusic,
    Soundcloud,
}

impl WebApp {
    pub const ALL: [WebApp; 3] = [Self::YoutubeMusic, Self::AppleMusic, Self::Soundcloud];

    pub fn source(self) -> SourceId {
        match self {
            Self::YoutubeMusic => SourceId::Youtube,
            Self::AppleMusic => SourceId::Apple,
            Self::Soundcloud => SourceId::Soundcloud,
        }
    }

    pub fn from_source(s: SourceId) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.source() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::YoutubeMusic => "webapp-youtube-music",
            Self::AppleMusic => "webapp-apple-music",
            Self::Soundcloud => "webapp-soundcloud",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::YoutubeMusic => "YouTube Music",
            Self::AppleMusic => "Apple Music",
            Self::Soundcloud => "SoundCloud",
        }
    }

    pub fn home(self) -> &'static str {
        match self {
            Self::YoutubeMusic => "https://music.youtube.com/",
            Self::AppleMusic => "https://music.apple.com/",
            Self::Soundcloud => "https://soundcloud.com/discover",
        }
    }

    /// Domains (and their subdomains) the window may navigate to: the service and its sign-in pages.
    fn allowed_domains(self) -> &'static [&'static str] {
        match self {
            Self::YoutubeMusic => &["youtube.com", "google.com", "gstatic.com", "youtube-nocookie.com"],
            Self::AppleMusic => &["apple.com", "icloud.com", "mzstatic.com"],
            // SoundCloud, its media CDN, and the sign-in options its login page offers.
            Self::Soundcloud => &["soundcloud.com", "sndcdn.com", "accounts.google.com", "appleid.apple.com", "facebook.com"],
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
    matches!(app, WebApp::YoutubeMusic | WebApp::Soundcloud) && is_google_country_domain(&host)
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

/// Debug builds only: records where the service windows go, to diagnose sign-in problems.
/// Only scheme, host and path are written: query strings and fragments can carry
/// sign-in codes, so they are never logged. Release builds log nothing.
#[derive(Clone)]
struct DebugLog(Option<PathBuf>);

impl DebugLog {
    fn log(&self, w: WebApp, what: &str, url: &Url) {
        let Some(path) = &self.0 else { return };
        let safe = format!("{}://{}{}", url.scheme(), url.host_str().unwrap_or(""), url.path());
        let line = format!("{:?} {:?} {what}: {safe}\n", std::time::SystemTime::now(), w);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = std::io::Write::write_all(&mut f, line.as_bytes());
        }
    }
}

/// Where to place the service inside the main window (logical px).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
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
    debug: DebugLog,
}

impl WebApps {
    pub fn new(app: AppHandle, arbiter: Arc<Arbiter>, data_root: PathBuf) -> Arc<Self> {
        let debug = DebugLog(cfg!(debug_assertions).then(|| data_root.join("webapps-debug.log")));
        let me = Arc::new(Self { app, arbiter: arbiter.clone(), state: Mutex::new(HashMap::new()), data_root, debug });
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
            WebApp::Soundcloud => "soundcloud",
        })
    }

    fn webview(&self, w: WebApp) -> Option<Webview> {
        self.app.get_webview(w.label())
    }

    /// Show the service inside Pulse's main window at `bounds` (logical px of the
    /// content area), creating it on first use. Showing it again unmutes it.
    pub fn show(self: &Arc<Self>, w: WebApp, bounds: Bounds) -> Result<(), String> {
        let (pos, size) =
            (LogicalPosition::new(bounds.x, bounds.y), LogicalSize::new(bounds.width.max(1.0), bounds.height.max(1.0)));
        if let Some(wv) = self.webview(w) {
            wv.set_bounds(Rect { position: pos.into(), size: size.into() }).map_err(|e| e.to_string())?;
            #[cfg(target_os = "linux")]
            platform::place(&wv, &bounds);
            wv.show().map_err(|e| e.to_string())?;
            if self.states()[&w].muted {
                self.set_muted(w, false); // coming back to it means you want to hear it
            }
            return Ok(());
        }
        let main = self.app.get_window("main").ok_or("main window not found")?;
        let (nav_app, popup_app) = (self.app.clone(), self.app.clone());
        let (dbg1, dbg2, dbg3) = (self.debug.clone(), self.debug.clone(), self.debug.clone());
        let builder = WebviewBuilder::new(w.label(), WebviewUrl::External(w.home().parse().unwrap()))
            .data_directory(self.profile_dir(w))
            .on_navigation(move |url| {
                let ok = navigation_allowed(w, url);
                dbg1.log(w, if ok { "navigate" } else { "navigate BLOCKED" }, url);
                if !ok && url.scheme() == "https" {
                    // Not part of the service: open it in the normal browser instead.
                    let _ = nav_app.opener().open_url(url.as_str(), None::<&str>);
                }
                ok
            })
            .on_new_window(move |url, _| {
                let ok = navigation_allowed(w, &url);
                dbg2.log(w, if ok { "popup" } else { "popup BLOCKED" }, &url);
                if ok {
                    tauri::webview::NewWindowResponse::Allow // e.g. sign-in popups
                } else {
                    let _ = popup_app.opener().open_url(url.as_str(), None::<&str>);
                    tauri::webview::NewWindowResponse::Deny
                }
            })
            .on_page_load(move |_, p| dbg3.log(w, &format!("page {:?}", p.event()), p.url()));
        let wv = main.add_child(builder, pos, size).map_err(|e| e.to_string())?;
        #[cfg(target_os = "linux")]
        platform::place(&wv, &bounds);
        self.update(w, |s| *s = WebAppState { open: true, playing: false, muted: false });
        self.watch_audio(w, &wv);
        Ok(())
    }

    /// Hide it (when you go to another section). It keeps playing.
    pub fn hide(&self, w: WebApp) {
        if let Some(wv) = self.webview(w) {
            let _ = wv.hide();
        }
    }

    /// Mute/unmute the window. Unmuting something that's playing makes it the active source.
    pub fn set_muted(self: &Arc<Self>, w: WebApp, muted: bool) {
        if let Some(wv) = self.webview(w) {
            platform::set_muted(&wv, muted);
        }
        let st = self.update(w, |s| s.muted = muted);
        if !muted && st.playing {
            self.activate(w);
        }
    }

    pub fn close(&self, w: WebApp) {
        if let Some(wv) = self.webview(w) {
            let _ = wv.close();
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
        if let Ok(u) = Url::parse(if playing { "audio://playing" } else { "audio://stopped" }) {
            self.debug.log(w, "audio", &u);
        }
        let st = self.update(w, |s| s.playing = playing);
        if playing && !st.muted {
            self.activate(w); // pauses local/Spotify, mutes the other web app
        }
    }

    fn watch_audio(self: &Arc<Self>, w: WebApp, wv: &Webview) {
        let me = self.clone();
        platform::watch_audio(wv, move |playing| me.on_audio(w, playing));
    }
}

/// Lets the arbiter silence a web app when another source starts.
struct WebAppControl {
    apps: Arc<WebApps>,
    which: WebApp,
}

impl SourceControl for WebAppControl {
    fn pause(&self) {
        // The YouTube source also has an API-driven player in the UI: ask it to pause.
        if self.which == WebApp::YoutubeMusic {
            let _ = self.apps.app.emit("youtube://pause", ());
        }
        let st = self.apps.states()[&self.which];
        if st.open && !st.muted {
            self.apps.set_muted(self.which, true);
        }
    }
}

#[cfg(windows)]
mod platform {
    use tauri::Webview;
    use webview2_com::IsDocumentPlayingAudioChangedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::{BOOL, Interface};

    fn core8(wv: &tauri::webview::PlatformWebview) -> Option<ICoreWebView2_8> {
        unsafe { wv.controller().CoreWebView2().ok()?.cast::<ICoreWebView2_8>().ok() }
    }

    pub fn set_muted(wv: &Webview, muted: bool) {
        let _ = wv.with_webview(move |pw| {
            if let Some(c) = core8(&pw) {
                unsafe {
                    let _ = c.SetIsMuted(muted);
                }
            }
        });
    }

    pub fn watch_audio(wv: &Webview, on_change: impl Fn(bool) + Send + 'static) {
        let _ = wv.with_webview(move |pw| {
            let Some(c) = core8(&pw) else {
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

#[cfg(target_os = "linux")]
mod platform {
    use tauri::Webview;
    use webkit2gtk::WebViewExt;

    pub fn set_muted(wv: &Webview, muted: bool) {
        let _ = wv.with_webview(move |pw| pw.inner().set_is_muted(muted));
    }

    pub fn watch_audio(wv: &Webview, on_change: impl Fn(bool) + Send + 'static) {
        let _ = wv.with_webview(move |pw| {
            pw.inner().connect_is_playing_audio_notify(move |v| on_change(v.is_playing_audio()));
        });
    }

    /// Put the service's web view over the main UI at `bounds` (logical px).
    ///
    /// On Linux, Tauri packs extra web views into the window's vertical box next to
    /// the main one and ignores their position, so the service ends up covering part
    /// of the app. The first time, move the main web view into a `gtk::Overlay` and
    /// float the service on top of it, placed with margins.
    pub fn place(wv: &Webview, bounds: &super::Bounds) {
        use gtk::prelude::*;
        let (x, y) = (bounds.x.round() as i32, bounds.y.round() as i32);
        let (w, h) = (bounds.width.max(1.0).round() as i32, bounds.height.max(1.0).round() as i32);
        let _ = wv.with_webview(move |pw| {
            let child: gtk::Widget = pw.inner().upcast();
            if let Some(vbox) = child.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) {
                let overlay = vbox.children().into_iter().find_map(|c| c.downcast::<gtk::Overlay>().ok());
                let overlay = overlay.unwrap_or_else(|| {
                    let overlay = gtk::Overlay::new();
                    if let Some(main) = vbox.children().into_iter().find(|c| c != &child) {
                        vbox.remove(&main); // `main` holds a reference, so it survives the move
                        overlay.add(&main);
                    }
                    vbox.pack_start(&overlay, true, true, 0);
                    overlay.show();
                    overlay
                });
                vbox.remove(&child);
                overlay.add_overlay(&child);
            }
            child.set_halign(gtk::Align::Start);
            child.set_valign(gtk::Align::Start);
            child.set_margin_start(x);
            child.set_margin_top(y);
            child.set_size_request(w, h);
        });
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use tauri::Webview;
    pub fn set_muted(_: &Webview, _: bool) {}
    pub fn watch_audio(_: &Webview, _: impl Fn(bool) + Send + 'static) {}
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
    fn soundcloud_window_stays_on_soundcloud_and_its_sign_in() {
        let s = WebApp::Soundcloud;
        assert!(ok(s, "https://soundcloud.com/discover"));
        assert!(ok(s, "https://secure.soundcloud.com/signin"));
        assert!(ok(s, "https://i1.sndcdn.com/artworks-x.jpg"));
        assert!(ok(s, "https://accounts.google.com/o/oauth2/auth"));
        assert!(!ok(s, "https://music.youtube.com/"), "never another service");
        assert!(!ok(s, "https://music.apple.com/"), "Apple sign-in only, not Apple Music");
        assert!(!ok(s, "https://soundcloud.com.evil.io/"));
        assert!(!ok(s, "http://soundcloud.com/"), "https only");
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
        assert_eq!(WebApp::Soundcloud.source(), SourceId::Soundcloud);
        assert_eq!(WebApp::from_source(SourceId::Spotify), None);
        assert_ne!(WebApp::YoutubeMusic.label(), WebApp::AppleMusic.label());
    }
}
