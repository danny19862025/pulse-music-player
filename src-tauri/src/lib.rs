//! Resonance core.
//!
//! Module layout follows docs/PLAN.md §4. Each module is filled in during the
//! phase that owns it; Phase 0 only establishes the skeleton and the IPC path.

pub mod app_info;
pub mod audio;
pub mod library;

/// Entry point shared by the desktop binary (and, later, other targets).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info::app_info])
        .run(tauri::generate_context!())
        .expect("error while running Resonance");
}
