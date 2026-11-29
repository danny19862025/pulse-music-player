# Step 2c — Compatibility test results (2026-11-29)

A throwaway test (now removed) ran inside Resonance's own WebView2 windows on this PC.
WebView2/Edge 158.

| Test | Dev (`http://localhost:1420`) | Installed-style (`http://tauri.localhost`) | Installed-style (`https://tauri.localhost`) |
|---|---|---|---|
| Secure context (DRM needs it) | yes | yes | yes |
| Widevine / PlayReady / ClearKey key systems | all available | all available | all available |
| **Real Widevine stream** (Google Shaka test asset: licence request + decrypt + playback) | playing | playing | playing |
| YouTube IFrame embedded player (muted autoplay) | playing | playing | playing |
| `music.youtube.com` in its own window | loads ("YouTube Music") | loads | loads |
| `music.apple.com` in its own window | loads ("Apple Music – Web Player") | loads | loads |

## What this means

- **DRM is not a blocker** on Windows: protected streams (what Apple Music needs) play inside Resonance.
- **YouTube's embed works** inside Resonance, so no "Error 153" here.
- **Not tested (needs you):** signing in. Google may refuse sign-in inside embedded app windows. Apple sign-in on the web player is expected to work but is unverified.

## Options

1. **Official web apps in their own windows** (YouTube Music, Apple Music web player)
   - Real YouTube Music, and Apple Music without the $99/yr developer membership.
   - Resonance doesn't script or scrape them. It uses WebView2's own audio APIs to detect when a window is playing (to pause other sources) and to **mute** it when another source starts, which keeps the "one source at a time" rule.
   - Limits: browsing and controls stay inside each service's page, not Resonance's player bar.
2. **Apple MusicKit JS** (plan option): deeper integration (library in Resonance's UI, player bar control). Needs the Apple Developer Program.
3. **YouTube Data API + embed** (plan option): YouTube (videos), search and playlists in Resonance's UI. Not YouTube Music.

## Side findings fixed during the test

- A partial **Visual Studio 18** install (13:44 today) lacks the x64 C runtime and broke builds. Workaround: `scripts\with-vs2022.cmd <command>` builds with the 2022 Build Tools. Fix VS 18 (add "Desktop development with C++") or remove it to drop the workaround.
- The npm `@tauri-apps/api` (2.13) didn't match the Rust `tauri` crate (2.12). The installer build refuses that, so npm is pinned to `~2.12` until the Tauri plugins support 2.13.
