# Music Player — Plan

Status: **approved 2026-11-29**. Phases 0–3 built (see README); Phase 4 (Jellyfin/Navidrome) next.

## 1. Assumptions (you skipped these — correct me if wrong)

| Question | Assumed answer |
|---|---|
| Local library | Yes, you have local files. Design for **up to ~100k tracks**, across several root folders, local or mapped network drives. |
| YouTube Music, Amazon Music | YouTube via the official embedded player (Phase 2); Amazon Music **parked** (closed beta). |
| Spotify / Apple Music | Stay in later phases. Account needs (Premium, Apple Developer membership) are decided when we get there. |
| Name | Working name **"Resonance"**; easy to change. |

## 2. Framework decision: **Tauri 2 + Rust audio core**

### Why not let the webview play the audio?
Your Phase 1 asks for gapless, ReplayGain, **bit-perfect WASAPI exclusive output**, EQ and crossfade.
An HTML `<audio>` element can't do exclusive mode or true sample-accurate gapless playback, and that applies to Tauri and Electron alike. So local audio
**must** be native code. Rust is a good fit: safe, fast, and has mature crates for decoding (`symphonia`), tags (`lofty`) and output (`cpal`, `wasapi`).

### Tauri vs Electron

| | Tauri 2 | Electron |
|---|---|---|
| Install size / RAM | ~10 MB / low (uses system WebView2) | ~150 MB / higher (ships Chromium) |
| Native audio core | Rust in-process, first-class | Needs a Node native addon or sidecar |
| Widevine DRM (Spotify SDK) | WebView2 is Edge-based, so it *may* work; **unverified** | Stock Electron: no. castLabs fork: yes, but forum reports say the Spotify SDK still fails at the licence step |
| macOS DRM | WKWebView = FairPlay only (Apple Music OK, Spotify SDK likely not) | castLabs Widevine |
| Linux DRM | WebKitGTK: no Widevine | castLabs Widevine |

**Choice: Tauri.** The audio quality you asked for needs a native core either way, and Tauri gives it to us with the
smallest, fastest app. DRM doesn't decide this, because **neither** option has a proven route for the Spotify SDK in an embedded app.
That gets handled per service (§3), each in its own isolated window, so it never touches the local player.

**Risk check before Spotify/Apple phases:** a throwaway spike tests a public Widevine/FairPlay demo stream,
then the real SDKs, inside WebView2. We decide those phases from the result, not from guesses.

## 3. Streaming services — official routes (checked 2026-11-28)

| Service | Official route | Plan |
|---|---|---|
| Jellyfin / Navidrome | Open REST / Subsonic APIs, no DRM | **Phase 3.** Plays through our own Rust engine, but in its own section with its own queue |
| Spotify | Web API + Web Playback SDK. Dev Mode: owner needs **Premium**, ≤5 users, Widevine required | **Phase 4.** Option A: SDK in an isolated webview (if spike passes). Option B (always works, no DRM in our app): use the Web API to **remote-control the official Spotify app** (Spotify Connect) |
| Apple Music | MusicKit JS v3. Needs **Apple Developer Program** (~$99/yr) + Apple Music sub | **Phase 5**, in an isolated webview, if the DRM spike passes |
| YouTube Music | No music-library API. YouTube API policy bans altering playback and separating audio | **Parked**: no compliant way |
| Amazon Music | Web API is **closed beta**, approved developers only | **Parked** until access opens |

### Isolation rules (built into the architecture)
- Each service is its own **module + section + queue + player**. No shared queue type, no cross-service playlists.
- Local/Jellyfin audio goes through our engine; Spotify/Apple audio stays inside their own SDK/app. They are never mixed or resampled together.
- Starting playback in one section **pauses** the others. They never play at the same time.
- Tokens are stored in **Windows Credential Manager** (`keyring` crate), never in code, config files or Git. OAuth uses PKCE (no client secret in the app).
- No scraping, unofficial APIs, downloading of streamed audio, or DRM workarounds. Ever.

## 4. Architecture

```
┌──────────────── Tauri window(s): UI (TypeScript + Svelte) ───────────────┐
│  Dockable panels · themes (CSS variables) · shortcuts · mini player      │
└──────────────▲──────────────────── IPC (commands + events) ──────────────┘
               │
┌──────────────┴──────────────── Rust core ───────────────────────────────┐
│ library/   scanner (walkdir+rayon), tags (lofty), watcher (notify),      │
│            SQLite + FTS5 search, artwork cache                           │
│ playback/  decoder (symphonia) → gapless pre-roll → ReplayGain → EQ      │
│            (biquads) → crossfade → output: WASAPI shared | exclusive     │
│ queue/     queue, shuffle, repeat, history (local section only)          │
│ os/        Windows media overlay (SMTC), taskbar buttons, media keys     │
│ settings/  JSON config + layout presets in %APPDATA%                     │
└──────────────────────────────────────────────────────────────────────────┘
```

**Bit-perfect mode note:** exclusive mode sends samples untouched, so EQ, ReplayGain, crossfade and software volume are
**automatically bypassed** while it's on. The UI shows this clearly. It's how bit-perfect works, not a bug.

## 5. Phases

| Phase | Scope | Done when |
|---|---|---|
| **0. Setup** | Install Node LTS, scaffold Tauri app, Git repo, CI-style test script | Empty app launches; `cargo test` + UI tests run |
| **1. Local player** | Library scan (multiple roots), tag reading, artwork, fast search, albums/artists/tracks/folders views, playlists (+ M3U import/export), queue, play/pause/seek/next/prev/shuffle/repeat/volume, gapless, ReplayGain (track/album), EQ (10-band + presets), crossfade, WASAPI exclusive, media keys + overlay (taskbar buttons moved to Phase 3) | Scan of a test library passes, gapless boundary test passes, manual listening checklist passes |
| **2. Streaming** | Spotify (remote control), Apple Music (MusicKit), YouTube (official embed); each its own section, queue and player. Amazon parked. Details: [STREAMING-PLAN.md](STREAMING-PLAN.md) | Official APIs only; one source plays at a time; tokens only in Credential Manager |
| **3. Customisation** | Themes (dark/light/custom), accent colour (manual or from album art), fonts, dockable/resizable panels, mini player window, **taskbar buttons**, rebindable shortcuts, saved layout presets, import/export theme files | Layout survives restart; every shortcut is rebindable; presets switch instantly |
| **4. Jellyfin / Navidrome** | Server login (token in Credential Manager), browse, search, stream through our engine, own queue | Plays from a test server; tokens never written to disk in plain text |
| **5. Linux / macOS** | Port OS integration (MPRIS / Now Playing), output backends | Builds and passes tests on each OS |

Each phase: build → test → explain the decisions → commit to Git → you approve before the next one starts.

## 6. Testing approach
- **Rust unit tests:** tag parsing, scanner on a generated fixture library, search ranking, queue logic,
  ReplayGain maths, EQ filter response, **gapless test** (two generated sine-wave files joined: assert no silence or click at the boundary).
- **UI tests:** Vitest for state and stores, plus a scripted smoke test of the main flows.
- **Manual checklist** for things only ears can judge (exclusive mode with your DAC, crossfade feel).
- Fixture audio is **generated by the tests**. No copyrighted music in the repo.

## 7. What I need from you
1. Approve (or change) this plan and the mockup (`docs/mockup.html`).
2. OK for me to install **Node.js LTS** via `winget` (or you can install it yourself).
