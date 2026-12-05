//! Pulse core.
//!
//! Module layout follows docs/PLAN.md §4.

pub mod app;
pub mod app_info;
pub mod audio;
pub mod commands;
pub mod library;
pub mod oauth;
pub mod player;
pub mod secrets;
pub mod server;
pub mod server_commands;
pub mod settings;
pub mod sources;
pub mod spotify;
pub mod spotify_commands;
pub mod taskbar;
pub mod webapps;
pub mod youtube;
pub mod youtube_commands;

use tauri::Manager;

/// Entry point shared by the desktop binary (and, later, other targets).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // Cover art from your media server, fetched by the Rust side (credentials stay here).
        .register_asynchronous_uri_scheme_protocol("srvimg", |ctx, request, responder| {
            server_commands::image_protocol(ctx.app_handle(), request, responder)
        })
        .setup(|app| {
            let handle = app.handle().clone();
            let state = app::AppState::init(&handle)?;
            app.manage(state);
            app::AppState::attach_media_overlay(&handle);
            #[cfg(windows)]
            install_taskbar_buttons(&handle);
            #[cfg(target_os = "linux")]
            if std::env::var_os("PULSE_WEB_CONSOLE").is_some() {
                // Debug aid (PULSE_WEB_CONSOLE=1): print the web view's console, load failures and crashes to stdout.
                use tauri::Manager;
                use webkit2gtk::{SettingsExt, WebViewExt};
                if let Some(w) = handle.get_webview_window("main") {
                    let _ = w.with_webview(|pw| {
                        if let Some(s) = pw.inner().settings() {
                            s.set_enable_write_console_messages_to_stdout(true);
                        }
                        pw.inner().connect_load_failed(|_, _, uri, err| {
                            println!("[web] load failed {uri}: {err}");
                            false
                        });
                        pw.inner().connect_web_process_terminated(|_, r| println!("[web] process ended: {r:?}"));
                    });
                }
            }
            app::AppState::restart_watcher(&handle);
            // Pick up changes made while the app was closed.
            if !app.state::<app::AppState>().folders().is_empty() {
                app::AppState::start_scan(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event
                && window.label() == "main"
            {
                let state = window.state::<app::AppState>();
                state.save_session();
                let _ = state.save_settings();
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_info::app_info,
            app_info::open_about_link,
            app_info::check_for_update,
            app_info::open_settings_folder,
            commands::library_stats,
            commands::library_albums,
            commands::library_recent,
            commands::library_artists,
            commands::library_artist_albums,
            commands::library_album_tracks,
            commands::library_tracks,
            commands::library_track_ids,
            commands::library_search,
            commands::library_info,
            commands::library_add_folder,
            commands::library_remove_folder,
            commands::library_rescan,
            commands::library_set_watch,
            commands::player_snapshot,
            commands::player_play_tracks,
            commands::player_play_album,
            commands::player_play_playlist,
            commands::player_enqueue,
            commands::player_toggle,
            commands::player_next,
            commands::player_previous,
            commands::player_stop,
            commands::player_seek,
            commands::player_set_volume,
            commands::player_set_shuffle,
            commands::player_set_repeat,
            commands::queue_get,
            commands::queue_jump,
            commands::queue_remove,
            commands::queue_move,
            commands::queue_clear,
            commands::playlists_list,
            commands::playlist_create,
            commands::playlist_rename,
            commands::playlist_delete,
            commands::playlist_tracks,
            commands::playlist_add,
            commands::playlist_set,
            commands::playlist_import,
            commands::playlist_export,
            commands::settings_get,
            commands::settings_set_audio,
            commands::settings_set_ui,
            commands::audio_devices,
            commands::sources_status,
            commands::services_get,
            commands::services_set,
            commands::source_set_secret,
            commands::source_disconnect,
            spotify_commands::spotify_sign_in,
            spotify_commands::spotify_disconnect,
            spotify_commands::spotify_me,
            spotify_commands::spotify_playlists,
            spotify_commands::spotify_playlist,
            spotify_commands::spotify_playlist_items,
            spotify_commands::spotify_saved_albums,
            spotify_commands::spotify_saved_tracks,
            spotify_commands::spotify_album,
            spotify_commands::spotify_album_tracks,
            spotify_commands::spotify_search,
            spotify_commands::spotify_state,
            spotify_commands::spotify_devices,
            spotify_commands::spotify_queue,
            spotify_commands::spotify_play,
            spotify_commands::spotify_toggle,
            spotify_commands::spotify_next,
            spotify_commands::spotify_previous,
            spotify_commands::spotify_seek,
            spotify_commands::spotify_volume,
            spotify_commands::spotify_shuffle,
            spotify_commands::spotify_repeat,
            spotify_commands::spotify_transfer,
            spotify_commands::spotify_add_to_queue,
            spotify_commands::open_external,
            spotify_commands::spotify_client_id_info,
            commands::webapps_state,
            commands::webapp_show,
            commands::webapp_hide,
            commands::webapp_set_muted,
            commands::webapp_close,
            commands::webapp_clear_data,
            commands::read_text_file,
            commands::write_text_file,
            commands::mini_toggle,
            server_commands::server_info,
            server_commands::server_check_url,
            server_commands::server_connect,
            server_commands::server_disconnect,
            server_commands::server_albums,
            server_commands::server_album,
            server_commands::server_artists,
            server_commands::server_artist_albums,
            server_commands::server_search,
            server_commands::server_playlists,
            server_commands::server_playlist,
            taskbar_set_playing,
            youtube_commands::youtube_sign_in,
            youtube_commands::youtube_disconnect,
            youtube_commands::youtube_me,
            youtube_commands::youtube_playlists,
            youtube_commands::youtube_playlist_items,
            youtube_commands::youtube_liked,
            youtube_commands::youtube_search,
            youtube_commands::youtube_playing,
            youtube_commands::youtube_client_info,
            youtube_commands::youtube_set_client,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Pulse");
}

/// Taskbar thumbnail buttons: clicks go to the UI, which controls the active source.
#[cfg(windows)]
fn install_taskbar_buttons(app: &tauri::AppHandle) {
    use tauri::Emitter;
    let Some(hwnd) = app.get_webview_window("main").and_then(|w| w.hwnd().ok()) else { return };
    let raw = hwnd.0 as isize; // HWND isn't Send; pass the raw value to the UI thread
    let (events, runner) = (app.clone(), app.clone());
    let _ = runner.run_on_main_thread(move || {
        let hwnd = windows::Win32::Foundation::HWND(raw as *mut _);
        taskbar::install(hwnd, move |id| {
            let cmd = match id {
                taskbar::PREVIOUS => "previous",
                taskbar::PLAY_PAUSE => "togglePlay",
                taskbar::NEXT => "next",
                _ => return,
            };
            let _ = events.emit("taskbar://command", cmd);
        });
    });
}

/// Keep the taskbar's middle button showing Play or Pause.
#[tauri::command]
fn taskbar_set_playing(app: tauri::AppHandle, playing: bool) {
    #[cfg(windows)]
    if let Some(hwnd) = app.get_webview_window("main").and_then(|w| w.hwnd().ok()) {
        let raw = hwnd.0 as isize;
        let _ = app
            .run_on_main_thread(move || taskbar::set_playing(windows::Win32::Foundation::HWND(raw as *mut _), playing));
    }
    #[cfg(not(windows))]
    let _ = (app, playing);
}
