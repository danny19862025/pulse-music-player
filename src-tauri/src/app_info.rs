//! Basic build/runtime information, used by the UI to prove the Rust ⇄ UI
//! IPC path works end to end.

use serde::Serialize;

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
        name: "Resonance",
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    }
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    current()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_name_and_crate_version() {
        let info = current();
        assert_eq!(info.name, "Resonance");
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
}
