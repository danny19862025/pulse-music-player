//! Music sources (local files and streaming services) and the arbiter that
//! guarantees only one of them plays at a time. Sources never share queues,
//! content or audio; the arbiter is the only thing that knows about all of them.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::secrets::SecretStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceId {
    Local,
    Spotify,
    Apple,
    Youtube,
    /// SoundCloud's own website inside Pulse (its API needs a paid Artist Pro account and a server-side secret).
    Soundcloud,
    /// Your own Jellyfin / Subsonic (Navidrome…) server.
    Server,
}

impl SourceId {
    pub const ALL: [SourceId; 6] = [Self::Local, Self::Server, Self::Spotify, Self::Apple, Self::Youtube, Self::Soundcloud];

    pub fn key(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Spotify => "spotify",
            Self::Apple => "apple",
            Self::Youtube => "youtube",
            Self::Server => "server",
            Self::Soundcloud => "soundcloud",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "Local files",
            Self::Spotify => "Spotify",
            Self::Apple => "Apple Music",
            Self::Youtube => "YouTube Music",
            Self::Server => "My server",
            Self::Soundcloud => "SoundCloud",
        }
    }

    /// The only secret names a source may store (the UI can't write arbitrary keys).
    pub fn secret_keys(self) -> &'static [&'static str] {
        match self {
            Self::Local => &[],
            Self::Spotify => &["access_token", "refresh_token"],
            Self::Apple => &["musickit_private_key", "music_user_token"],
            Self::Youtube => &["api_key", "oauth_client_secret", "access_token", "refresh_token"],
            // Subsonic needs the password to sign each request; Jellyfin only keeps a token.
            Self::Server => &["password", "token"],
            // The website keeps its own sign-in; Pulse stores nothing for SoundCloud.
            Self::Soundcloud => &[],
        }
    }
}

/// Non-secret per-service configuration, stored in settings.json.
/// Anything that grants access (tokens, keys, secrets) goes to the credential store instead.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServiceSettings {
    pub spotify: SpotifyConfig,
    pub apple: AppleConfig,
    pub youtube: YoutubeConfig,
    pub server: ServerConfig,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SpotifyConfig {
    /// Public identifier of *your* Spotify developer app (not a secret with PKCE).
    pub client_id: Option<String>,
    /// Device to control (Spotify Connect device id).
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppleConfig {
    pub team_id: Option<String>,
    pub key_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct YoutubeConfig {
    pub oauth_client_id: Option<String>,
}

/// Client ID built into this copy of the app from `spotify.local.json` (see build.rs), if any.
pub const BUNDLED_SPOTIFY_CLIENT_ID: Option<&str> = option_env!("RESONANCE_SPOTIFY_CLIENT_ID");

/// Google OAuth client built into this copy of the app from `youtube.local.json`, if any.
pub const BUNDLED_YT_CLIENT: Option<(&str, &str)> =
    match (option_env!("RESONANCE_YT_CLIENT_ID"), option_env!("RESONANCE_YT_CLIENT_SECRET")) {
        (Some(i), Some(s)) => Some((i, s)),
        _ => None,
    };

/// YouTube OAuth client to use: an override (id in settings + secret in the credential
/// store) wins over the built-in one.
pub fn youtube_client(cfg: &ServiceSettings, secrets: &dyn SecretStore) -> Option<crate::youtube::ClientCreds> {
    let id = cfg.youtube.oauth_client_id.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let secret = secrets.get("youtube", "oauth_client_secret").ok().flatten();
    match (id, secret) {
        (Some(id), Some(secret)) => Some(crate::youtube::ClientCreds { id: id.into(), secret }),
        _ => BUNDLED_YT_CLIENT.map(|(id, secret)| crate::youtube::ClientCreds { id: id.into(), secret: secret.into() }),
    }
}

/// The Spotify Client ID to use: an override saved in settings wins over the built-in one.
pub fn spotify_client_id(cfg: &ServiceSettings) -> Option<String> {
    effective_client_id(cfg.spotify.client_id.as_deref(), BUNDLED_SPOTIFY_CLIENT_ID)
}

fn effective_client_id(saved: Option<&str>, bundled: Option<&str>) -> Option<String> {
    saved.map(str::trim).filter(|s| !s.is_empty()).or(bundled).map(str::to_string)
}

/// Your media server: address and username only (the password/token is in the credential store).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerConfig {
    pub kind: Option<crate::server::ServerKind>,
    pub url: Option<String>,
    pub username: Option<String>,
    /// Jellyfin user id (returned at sign-in).
    pub user_id: Option<String>,
    /// Stable id Jellyfin shows for this device.
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourceStatus {
    pub id: SourceId,
    pub name: &'static str,
    /// Built in this version of the app.
    pub available: bool,
    /// You've entered the app/developer details it needs.
    pub configured: bool,
    /// Signed in / authorised.
    pub connected: bool,
    pub active: bool,
}

pub fn status(id: SourceId, cfg: &ServiceSettings, secrets: &dyn SecretStore, active: SourceId) -> SourceStatus {
    let has = |k: &str| secrets.exists(id.key(), k);
    let set = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());
    let (configured, connected) = match id {
        SourceId::Local => (true, true),
        SourceId::Spotify => (spotify_client_id(cfg).is_some(), has("refresh_token")),
        SourceId::Apple => {
            (set(&cfg.apple.team_id) && set(&cfg.apple.key_id) && has("musickit_private_key"), has("music_user_token"))
        }
        SourceId::Youtube => (youtube_client(cfg, secrets).is_some(), has("refresh_token")),
        SourceId::Soundcloud => (true, false),
        SourceId::Server => (cfg.server.url.is_some() && cfg.server.kind.is_some(), has("password") || has("token")),
    };
    SourceStatus {
        id,
        name: id.name(),
        // Streaming sources are switched on as each sub-phase lands (2b Spotify, 2d Apple, 2e YouTube).
        // Apple Music and YouTube Music run as their official web apps (see webapps.rs).
        available: true,
        configured,
        connected,
        active: id == active,
    }
}

/// Something that can be told to stop playing.
pub trait SourceControl: Send + Sync {
    fn pause(&self);
}

pub struct Arbiter {
    active: Mutex<SourceId>,
    controls: Mutex<HashMap<SourceId, Arc<dyn SourceControl>>>,
}

impl Default for Arbiter {
    fn default() -> Self {
        Self { active: Mutex::new(SourceId::Local), controls: Mutex::new(HashMap::new()) }
    }
}

impl Arbiter {
    pub fn register(&self, id: SourceId, control: Arc<dyn SourceControl>) {
        self.controls.lock().unwrap().insert(id, control);
    }

    pub fn active(&self) -> SourceId {
        *self.active.lock().unwrap()
    }

    /// `id` is about to play: pause every other source. Returns true if the active source changed.
    pub fn activate(&self, id: SourceId) -> bool {
        let changed = {
            let mut a = self.active.lock().unwrap();
            let changed = *a != id;
            *a = id;
            changed
        };
        // Pause outside the lock: a source's pause may itself report state changes.
        let others: Vec<_> =
            self.controls.lock().unwrap().iter().filter(|(k, _)| **k != id).map(|(_, c)| c.clone()).collect();
        for c in others {
            c.pause();
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::MemoryStore;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct Counter(AtomicUsize);
    impl SourceControl for Counter {
        fn pause(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn activating_a_source_pauses_all_others_and_never_itself() {
        let arb = Arbiter::default();
        let local = Arc::new(Counter::default());
        let spotify = Arc::new(Counter::default());
        let apple = Arc::new(Counter::default());
        arb.register(SourceId::Local, local.clone());
        arb.register(SourceId::Spotify, spotify.clone());
        arb.register(SourceId::Apple, apple.clone());

        assert!(arb.activate(SourceId::Spotify));
        assert_eq!(arb.active(), SourceId::Spotify);
        assert_eq!(local.0.load(Ordering::SeqCst), 1);
        assert_eq!(apple.0.load(Ordering::SeqCst), 1);
        assert_eq!(spotify.0.load(Ordering::SeqCst), 0);

        // Re-activating the same source still enforces exclusivity (e.g. another app resumed).
        assert!(!arb.activate(SourceId::Spotify));
        assert_eq!(local.0.load(Ordering::SeqCst), 2);
        assert_eq!(spotify.0.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn status_reflects_config_and_credentials() {
        let secrets = MemoryStore::default();
        let mut cfg = ServiceSettings::default();
        let s = status(SourceId::Spotify, &cfg, &secrets, SourceId::Local);
        assert!(!s.configured && !s.connected && !s.active);

        cfg.spotify.client_id = Some("abc123".into());
        secrets.set("spotify", "refresh_token", "r").unwrap();
        let s = status(SourceId::Spotify, &cfg, &secrets, SourceId::Spotify);
        assert!(s.configured && s.connected && s.active);

        // Apple needs all three pieces before it counts as configured.
        cfg.apple.team_id = Some("T".into());
        cfg.apple.key_id = Some("K".into());
        assert!(!status(SourceId::Apple, &cfg, &secrets, SourceId::Local).configured);
        secrets.set("apple", "musickit_private_key", "-----BEGIN PRIVATE KEY-----").unwrap();
        assert!(status(SourceId::Apple, &cfg, &secrets, SourceId::Local).configured);
    }

    #[test]
    fn settings_file_can_never_hold_credentials() {
        // Guard against a future field accidentally putting a secret in settings.json.
        let mut cfg = ServiceSettings::default();
        cfg.spotify.client_id = Some("x".into());
        cfg.spotify.device_id = Some("x".into());
        cfg.apple.team_id = Some("x".into());
        cfg.apple.key_id = Some("x".into());
        cfg.youtube.oauth_client_id = Some("x".into());
        let json = serde_json::to_string(&cfg).unwrap().to_lowercase();
        for banned in ["token", "secret", "password", "privatekey", "private_key", "apikey", "api_key"] {
            assert!(!json.contains(banned), "settings field looks like a credential: {banned} in {json}");
        }
    }

    #[test]
    fn saved_client_id_overrides_the_built_in_one() {
        assert_eq!(effective_client_id(None, Some("built")), Some("built".into()));
        assert_eq!(effective_client_id(Some("mine"), Some("built")), Some("mine".into()));
        assert_eq!(effective_client_id(Some("  "), Some("built")), Some("built".into()), "blank override ignored");
        assert_eq!(effective_client_id(None, None), None);
    }

    #[test]
    fn secret_whitelists_are_per_source() {
        assert!(SourceId::Local.secret_keys().is_empty());
        assert!(SourceId::Spotify.secret_keys().contains(&"refresh_token"));
        assert!(!SourceId::Spotify.secret_keys().contains(&"musickit_private_key"));
    }
}
