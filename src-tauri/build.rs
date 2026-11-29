fn main() {
    // Embed our manifest in *every* binary (the app and test executables) so the
    // dialog plugin's comctl32 v6 imports resolve when tests run, not just the app.
    let mut windows = tauri_build::WindowsAttributes::new_without_app_manifest();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest =
            std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("windows-app-manifest.xml");
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
        println!("cargo:rustc-link-arg=/WX"); // treat manifest warnings as errors
        windows = windows.window_icon_path("icons/icon.ico");
    }
    bundle_spotify_client_id();
    bundle_youtube_client();
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("tauri build");
}

/// Optional, git-ignored `spotify.local.json` → `{ "clientId": "<32 hex chars>" }`.
/// The Client ID is a *public* identifier of your Spotify developer app (PKCE uses no
/// secret); building it in means the app only needs to show "Sign in with Spotify".
fn bundle_spotify_client_id() {
    let path = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("spotify.local.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    // Tiny parser (no build dependencies): find "clientId": "<value>".
    let id =
        text.split("\"clientId\"").nth(1).and_then(|rest| rest.split('"').nth(1)).map(str::trim).unwrap_or_default();
    if id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit()) {
        println!("cargo:rustc-env=RESONANCE_SPOTIFY_CLIENT_ID={id}");
    } else {
        println!("cargo:warning=spotify.local.json: clientId should be the 32-character Client ID; ignoring it");
    }
}

/// Optional, git-ignored `youtube.local.json` →
/// `{ "clientId": "….apps.googleusercontent.com", "clientSecret": "…" }`
/// from a Google Cloud "Desktop app" OAuth client (Google documents installed-app
/// secrets as non-confidential; it still never goes in code or Git).
fn bundle_youtube_client() {
    let path = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("youtube.local.json");
    println!("cargo:rerun-if-changed={}", path.display());
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let field = |name: &str| {
        text.split(&format!("\"{name}\""))
            .nth(1)
            .and_then(|rest| rest.split('"').nth(1))
            .map(str::trim)
            .unwrap_or_default()
            .to_string()
    };
    // Accept our format, or the JSON Google lets you download for a Desktop client
    // ({"installed":{"client_id":…,"client_secret":…}}) saved as-is.
    let pick = |a: &str, b: &str| Some(field(a)).filter(|v| !v.is_empty()).unwrap_or_else(|| field(b));
    let (id, secret) = (pick("clientId", "client_id"), pick("clientSecret", "client_secret"));
    let ok_chars = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    if id.ends_with(".apps.googleusercontent.com") && ok_chars(&id) && ok_chars(&secret) {
        println!("cargo:rustc-env=RESONANCE_YT_CLIENT_ID={id}");
        println!("cargo:rustc-env=RESONANCE_YT_CLIENT_SECRET={secret}");
    } else {
        println!(
            "cargo:warning=youtube.local.json: needs clientId (….apps.googleusercontent.com) and clientSecret; ignoring it"
        );
    }
}
