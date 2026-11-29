//! Persistent settings and the last session (queue + position).
//! Stored as JSON in the app config folder. No secrets live here: streaming
//! credentials (later phases) go to the OS credential store.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::audio::dsp::{EqSettings, ReplayGainSettings};
use crate::audio::renderer::RenderSettings;
use crate::player::queue::Queue;
use crate::sources::ServiceSettings;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AudioSettings {
    pub replaygain: ReplayGainSettings,
    pub eq: EqSettings,
    pub crossfade_secs: f32,
    /// WASAPI exclusive, bit-perfect output.
    pub exclusive: bool,
    /// Output device id; None = system default.
    pub device: Option<String>,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            replaygain: Default::default(),
            eq: Default::default(),
            crossfade_secs: 0.0,
            exclusive: false,
            device: None,
        }
    }
}

impl AudioSettings {
    pub fn render(&self) -> RenderSettings {
        RenderSettings {
            replaygain: self.replaygain,
            eq: self.eq.clone(),
            crossfade_secs: self.crossfade_secs.clamp(0.0, 12.0),
            bit_perfect: self.exclusive,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub music_folders: Vec<PathBuf>,
    pub audio: AudioSettings,
    pub volume: f32,
    /// Watch music folders for changes and rescan automatically.
    pub watch_folders: bool,
    /// Streaming-service details that are *not* secret (client ids, team ids, chosen device).
    pub services: ServiceSettings,
    /// UI-owned preferences (theme, layout…) stored opaquely for Phase 2.
    pub ui: serde_json::Value,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            music_folders: vec![],
            audio: Default::default(),
            volume: 0.8,
            watch_folders: true,
            services: ServiceSettings::default(),
            ui: serde_json::Value::Object(Default::default()),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Session {
    pub queue: Queue,
    pub position_secs: f64,
}

/// Load JSON, falling back to defaults if missing or unreadable (a corrupt file is kept as .bak).
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            log::warn!("{} is unreadable ({e}); using defaults", path.display());
            let _ = std::fs::rename(path, path.with_extension("json.bak"));
            T::default()
        }),
        Err(_) => T::default(),
    }
}

/// Atomic save: write a temp file then rename, so a crash never leaves half a file.
pub fn save<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_tolerates_missing_fields() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        let mut s = AppSettings::default();
        s.music_folders.push("D:\\Music".into());
        s.audio.crossfade_secs = 3.0;
        save(&p, &s).unwrap();
        assert_eq!(load::<AppSettings>(&p), s);

        // Older/partial files still load; unknown keys are ignored.
        std::fs::write(&p, r#"{"volume":0.5,"futureKey":1}"#).unwrap();
        let s: AppSettings = load(&p);
        assert_eq!(s.volume, 0.5);
        assert!(s.watch_folders);
    }

    #[test]
    fn corrupt_file_falls_back_and_is_kept_as_backup() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        std::fs::write(&p, "{ not json").unwrap();
        assert_eq!(load::<AppSettings>(&p), AppSettings::default());
        assert!(p.with_extension("json.bak").exists());
    }
}
