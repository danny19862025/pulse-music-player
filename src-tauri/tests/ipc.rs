//! End-to-end IPC test: invokes the `app_info` command through Tauri's mock
//! runtime exactly as the UI would, without opening a real window.

use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{get_ipc_response, mock_builder, mock_context, noop_assets, INVOKE_KEY};
use tauri::webview::InvokeRequest;

#[test]
fn ui_can_invoke_app_info() {
    let app = mock_builder()
        .invoke_handler(tauri::generate_handler![resonance_lib::app_info::app_info])
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("mock webview builds");

    let res = get_ipc_response(
        &webview,
        InvokeRequest {
            cmd: "app_info".into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "http://tauri.localhost".parse().unwrap(),
            body: InvokeBody::default(),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
    )
    .expect("command succeeds");

    let json: serde_json::Value = res.deserialize().unwrap();
    assert_eq!(json["name"], "Resonance");
    assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
}
