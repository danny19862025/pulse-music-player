//! Keeps Resonance in sync with Spotify's player and enforces "one source at a time".

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::models::PlaybackState;
use super::{Spotify, SpotifyError};
use crate::sources::{Arbiter, SourceControl, SourceId};

/// After a source switch, ignore "Spotify is playing" reports for this long:
/// the pause request may not have reached Spotify yet.
const SWITCH_GRACE: Duration = Duration::from_secs(5);

pub struct SpotifyService {
    pub client: Arc<Spotify>,
    state: Mutex<Option<PlaybackState>>,
    grace_until: Mutex<Instant>,
}

/// What the poller wants the app to do after a check.
#[derive(Debug, PartialEq)]
pub enum PollOutcome {
    Unchanged,
    Changed(Option<PlaybackState>),
    /// Spotify started on this PC from outside Resonance: switch the active source to it.
    TookOver(Option<PlaybackState>),
    Wait(Duration),
    SignedOut,
}

impl SpotifyService {
    pub fn new(client: Arc<Spotify>) -> Arc<Self> {
        Arc::new(Self { client, state: Mutex::new(None), grace_until: Mutex::new(Instant::now()) })
    }

    pub fn state(&self) -> Option<PlaybackState> {
        self.state.lock().unwrap().clone()
    }

    pub fn is_playing(&self) -> bool {
        self.state.lock().unwrap().as_ref().is_some_and(|s| s.is_playing)
    }

    pub fn start_grace(&self) {
        *self.grace_until.lock().unwrap() = Instant::now() + SWITCH_GRACE;
    }

    /// How long to wait before the next check.
    pub fn poll_interval(&self, active: SourceId) -> Duration {
        if !self.client.is_connected() {
            Duration::from_secs(5)
        } else if active == SourceId::Spotify {
            Duration::from_millis(1500)
        } else {
            Duration::from_secs(10)
        }
    }

    /// One status check. Pure decision logic is in `decide` so it can be tested.
    pub async fn poll(&self, active: SourceId) -> PollOutcome {
        if !self.client.is_connected() {
            return PollOutcome::Unchanged;
        }
        match self.client.playback().await {
            Ok(st) => {
                let in_grace = Instant::now() < *self.grace_until.lock().unwrap();
                let prev = self.state.lock().unwrap().replace(st.clone().unwrap_or_default());
                decide(prev.as_ref(), st, active, in_grace)
            }
            Err(SpotifyError::RateLimited(s)) => PollOutcome::Wait(Duration::from_secs(s)),
            Err(SpotifyError::NeedsReauth | SpotifyError::NotConnected) => PollOutcome::SignedOut,
            Err(e) => {
                log::debug!("spotify poll: {e}");
                PollOutcome::Wait(Duration::from_secs(5))
            }
        }
    }

    /// Update the cached state right after a command (UI feels instant).
    pub async fn refresh_now(&self) -> Option<PlaybackState> {
        tokio::time::sleep(Duration::from_millis(350)).await; // let Spotify apply the command
        if let Ok(st) = self.client.playback().await {
            *self.state.lock().unwrap() = Some(st.clone().unwrap_or_default());
            return st;
        }
        self.state()
    }
}

/// Decide what a fresh playback state means for Resonance.
pub fn decide(
    prev: Option<&PlaybackState>,
    now: Option<PlaybackState>,
    active: SourceId,
    in_grace: bool,
) -> PollOutcome {
    let playing_here =
        now.as_ref().is_some_and(|s| s.is_playing && s.device.as_ref().is_some_and(|d| d.kind == "Computer"));
    if playing_here && active != SourceId::Spotify && !in_grace {
        return PollOutcome::TookOver(now);
    }
    if prev == now.as_ref() || (prev.is_none_or(|p| p == &PlaybackState::default()) && now.is_none()) {
        PollOutcome::Unchanged
    } else {
        PollOutcome::Changed(now)
    }
}

/// Lets the arbiter pause Spotify when another source starts.
pub struct SpotifyControl(pub Arc<SpotifyService>);

impl SourceControl for SpotifyControl {
    fn pause(&self) {
        self.0.start_grace();
        if self.0.is_playing() {
            let svc = self.0.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = svc.client.pause().await {
                    log::warn!("couldn't pause Spotify: {e}");
                }
                svc.refresh_now().await;
            });
        }
    }
}

/// Run the background poller. `on_outcome` reports changes to the app.
pub fn spawn_poller(
    svc: Arc<SpotifyService>,
    arbiter: Arc<Arbiter>,
    on_outcome: impl Fn(PollOutcome) + Send + Sync + 'static,
) {
    tauri::async_runtime::spawn(async move {
        loop {
            let active = arbiter.active();
            let mut wait = svc.poll_interval(active);
            match svc.poll(active).await {
                PollOutcome::Unchanged => {}
                PollOutcome::Wait(d) => wait = d.max(wait),
                other => on_outcome(other),
            }
            tokio::time::sleep(wait).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spotify::models::Device;

    fn st(playing: bool, kind: &str) -> PlaybackState {
        PlaybackState {
            is_playing: playing,
            device: Some(Device { kind: kind.into(), name: "x".into(), ..Default::default() }),
            ..Default::default()
        }
    }

    #[test]
    fn spotify_starting_on_this_pc_takes_over_from_local() {
        let r = decide(None, Some(st(true, "Computer")), SourceId::Local, false);
        assert!(matches!(r, PollOutcome::TookOver(_)));
    }

    #[test]
    fn no_takeover_during_grace_or_from_other_devices() {
        assert!(matches!(decide(None, Some(st(true, "Computer")), SourceId::Local, true), PollOutcome::Changed(_)));
        assert!(matches!(decide(None, Some(st(true, "Smartphone")), SourceId::Local, false), PollOutcome::Changed(_)));
    }

    #[test]
    fn unchanged_state_is_quiet() {
        let s = st(false, "Computer");
        assert_eq!(decide(Some(&s), Some(s.clone()), SourceId::Spotify, false), PollOutcome::Unchanged);
        assert_eq!(decide(None, None, SourceId::Local, false), PollOutcome::Unchanged);
    }
}
