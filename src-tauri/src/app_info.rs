//! Build/runtime information and the About dialog's helpers: opening its
//! links and checking GitHub for a newer release.

use serde::{Deserialize, Serialize};
use tauri_plugin_opener::OpenerExt;

pub const REPOSITORY: &str = "https://github.com/danny19862025/pulse-music-player";
/// The only pages the About dialog may open.
const ABOUT_LINKS: [&str; 4] = [
    "https://github.com/danny19862025",
    REPOSITORY,
    "https://github.com/danny19862025/pulse-music-player/releases/latest",
    "https://buymeacoffee.com/danny1986",
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
}

/// Pure function so it can be unit-tested without a running Tauri app.
pub fn current() -> AppInfo {
    AppInfo {
        name: "Pulse",
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    }
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    current()
}

/// Opens one of the About dialog's links in the default browser.
#[tauri::command]
pub fn open_about_link(app: tauri::AppHandle, url: String) -> Result<(), String> {
    if !ABOUT_LINKS.contains(&url.as_str()) {
        return Err("That link isn't one of Pulse's About links.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| format!("couldn't open your browser: {e}"))
}

/// Opens the folder that holds settings.json (and the last session) in the file manager.
#[tauri::command]
pub fn open_settings_folder(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener().open_path(dir.to_string_lossy(), None::<&str>).map_err(|e| format!("couldn't open the folder: {e}"))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    pub current: String,
    pub latest: String,
    pub newer: bool,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// "v1.2.3" / "1.2.3-beta" → [1, 2, 3]; anything unparsable counts as 0.
fn parse_version(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

fn is_newer(latest: &str, current: &str) -> bool {
    let (mut a, mut b) = (parse_version(latest), parse_version(current));
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

/// Asks GitHub for the latest stable release.
#[tauri::command]
pub async fn check_for_update() -> Result<UpdateCheck, String> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("Pulse/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let res = client
        .get("https://api.github.com/repos/danny19862025/pulse-music-player/releases/latest")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "Couldn't reach GitHub. Check your internet connection and try again.".to_string())?;
    if !res.status().is_success() {
        return Err(format!("GitHub didn't answer the update check ({}).", res.status()));
    }
    let release: Release = res.json().await.map_err(|_| "GitHub sent an unexpected reply.".to_string())?;
    let current = env!("CARGO_PKG_VERSION").to_string();
    let latest = release.tag_name.trim_start_matches(['v', 'V']).to_string();
    Ok(UpdateCheck { newer: is_newer(&latest, &current), current, latest })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_name_and_crate_version() {
        let info = current();
        assert_eq!(info.name, "Pulse");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert!(!info.os.is_empty());
    }

    #[test]
    fn serialises_with_camel_case_keys_for_the_ui() {
        let json = serde_json::to_value(current()).unwrap();
        for key in ["name", "version", "os", "arch"] {
            assert!(json.get(key).is_some(), "missing key {key}");
        }
    }

    #[test]
    fn compares_release_versions() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("0.1.1", "0.1"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0-beta", "0.1.0"));
        assert!(!is_newer("0.0.9", "0.1.0"));
    }

    #[test]
    fn only_opens_known_about_links() {
        assert!(ABOUT_LINKS.contains(&REPOSITORY));
        assert!(ABOUT_LINKS.iter().all(|l| l.starts_with("https://")));
    }
}
