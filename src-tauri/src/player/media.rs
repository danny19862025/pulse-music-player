//! Windows media overlay (System Media Transport Controls): shows the track
//! in the volume flyout / lock screen and makes the keyboard media keys work.
//! Uses souvlaki, which maps to MPRIS on Linux and Now Playing on macOS later.

use std::time::Duration;

use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};

use super::Snapshot;
use crate::audio::engine::PlaybackState;

/// What the overlay asks the player to do.
#[derive(Debug, Clone, Copy)]
pub enum MediaAction {
    Toggle,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    SeekTo(f64),
    SeekBy(f64),
}

pub struct MediaOverlay {
    controls: MediaControls,
    last_key: Option<(i64, Option<String>)>,
    playing: bool,
    artwork_dir: std::path::PathBuf,
}

// SAFETY: the SMTC objects are agile WinRT objects; access is serialised by the player's mutex.
unsafe impl Send for MediaOverlay {}

impl MediaOverlay {
    pub fn new(
        hwnd: Option<*mut std::ffi::c_void>,
        artwork_dir: std::path::PathBuf,
        on_action: impl Fn(MediaAction) + Send + 'static,
    ) -> Result<Self, String> {
        let config = PlatformConfig { dbus_name: "resonance", display_name: "Pulse Music Player", hwnd };
        let mut controls = MediaControls::new(config).map_err(|e| format!("{e:?}"))?;
        controls
            .attach(move |ev: MediaControlEvent| {
                let action = match ev {
                    MediaControlEvent::Toggle => MediaAction::Toggle,
                    MediaControlEvent::Play => MediaAction::Play,
                    MediaControlEvent::Pause => MediaAction::Pause,
                    MediaControlEvent::Stop => MediaAction::Stop,
                    MediaControlEvent::Next => MediaAction::Next,
                    MediaControlEvent::Previous => MediaAction::Previous,
                    MediaControlEvent::SetPosition(MediaPosition(d)) => MediaAction::SeekTo(d.as_secs_f64()),
                    MediaControlEvent::SeekBy(dir, d) => MediaAction::SeekBy(match dir {
                        souvlaki::SeekDirection::Forward => d.as_secs_f64(),
                        souvlaki::SeekDirection::Backward => -d.as_secs_f64(),
                    }),
                    MediaControlEvent::Seek(dir) => MediaAction::SeekBy(match dir {
                        souvlaki::SeekDirection::Forward => 10.0,
                        souvlaki::SeekDirection::Backward => -10.0,
                    }),
                    _ => return,
                };
                on_action(action);
            })
            .map_err(|e| format!("{e:?}"))?;
        Ok(Self { controls, last_key: None, playing: false, artwork_dir })
    }

    pub fn update(&mut self, s: &Snapshot) {
        let key = s.track.as_ref().map(|t| (t.id, t.meta.artwork.clone()));
        if key != self.last_key {
            self.last_key = key;
            let cover = s
                .track
                .as_ref()
                .and_then(|t| t.meta.artwork.as_ref())
                .map(|a| format!("file:///{}", self.artwork_dir.join(a).to_string_lossy().replace('\\', "/")));
            let meta = match &s.track {
                Some(t) => MediaMetadata {
                    title: Some(&t.meta.title),
                    artist: Some(&t.meta.artist),
                    album: Some(&t.meta.album),
                    cover_url: cover.as_deref(),
                    duration: Some(Duration::from_millis(t.meta.duration_ms)),
                },
                None => MediaMetadata::default(),
            };
            if let Err(e) = self.controls.set_metadata(meta) {
                log::debug!("media overlay metadata: {e:?}");
            }
        }
        self.playing = s.state == PlaybackState::Playing;
        self.set_playback(s.state, s.position);
    }

    pub fn update_position(&mut self, secs: f64) {
        // Windows extrapolates while playing; refresh occasionally so seeks show up.
        if self.playing && (secs.fract() < 0.2) && (secs as u64).is_multiple_of(5) {
            self.set_playback(PlaybackState::Playing, secs);
        }
    }

    fn set_playback(&mut self, state: PlaybackState, pos: f64) {
        let progress = Some(MediaPosition(Duration::from_secs_f64(pos.max(0.0))));
        let pb = match state {
            PlaybackState::Playing => MediaPlayback::Playing { progress },
            PlaybackState::Paused => MediaPlayback::Paused { progress },
            PlaybackState::Stopped => MediaPlayback::Stopped,
        };
        let _ = self.controls.set_playback(pb);
    }
}
