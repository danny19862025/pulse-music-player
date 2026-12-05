# Pulse Music Player

A customisable desktop music player for **Windows** and **Linux**: your own files, your Jellyfin or Navidrome server, Spotify, YouTube
Music, Apple Music and SoundCloud, all in one player with a 10-band equalizer.

[![Latest release](https://img.shields.io/github/v/release/danny19862025/pulse-music-player?label=latest&color=ff6b4a)](https://github.com/danny19862025/pulse-music-player/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/danny19862025/pulse-music-player/total?color=8b5cf6)](https://github.com/danny19862025/pulse-music-player/releases)
[![Linux build](https://github.com/danny19862025/pulse-music-player/actions/workflows/linux.yml/badge.svg)](https://github.com/danny19862025/pulse-music-player/actions/workflows/linux.yml)

## Download

**Version 0.2.0.** Pick your system and click to download:

| System | Download | Size | Install |
|---|---|---|---|
| 🪟 **Windows 10 / 11** (64-bit) | [**Pulse Music Player installer (.exe)**](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/Pulse.Music.Player_0.2.0_x64-setup.exe) | 4.9 MB | Double-click it. If "Windows protected your PC" appears: **More info → Run anyway**. No admin password needed. |
| 🐧 **Ubuntu, Debian, Mint, Pop!_OS, Zorin, elementary** | [**.deb package**](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/Pulse.Music.Player_0.2.0_amd64.deb) | 7.8 MB | Double-click it, or `sudo apt install ./Pulse*_amd64.deb` |
| 🐧 **Fedora, openSUSE** | [**.rpm package**](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/Pulse.Music.Player-0.2.0-1.x86_64.rpm) | 7.8 MB | `sudo dnf install ./Pulse*.rpm` (openSUSE: `sudo zypper install --allow-unsigned-rpm ./Pulse*.rpm`) |
| 🐧 **Any other Linux** (Arch, Manjaro, SteamOS, NixOS…) | [**AppImage**](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/Pulse.Music.Player_0.2.0_amd64.AppImage) | 82 MB | `chmod +x Pulse*.AppImage`, then double-click it |

**Build from source on Linux** (any distribution, three commands; the script installs everything it needs): see [LINUX.md](LINUX.md)

```bash
git clone https://github.com/danny19862025/pulse-music-player.git
cd pulse-music-player
./scripts/install-linux.sh
```

**Step-by-step help for every system and Linux distribution:** [INSTALL.md](INSTALL.md) ·
[friendly one-page guide (download, opens in your browser)](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/install-guide.html) · [all releases](https://github.com/danny19862025/pulse-music-player/releases)

**Website & Interactive Preview:** [danny19862025.github.io/pulse-music-player](https://danny19862025.github.io/pulse-music-player/)

See [docs/PLAN.md](docs/PLAN.md) for the full plan and [docs/mockup.html](docs/mockup.html) for the UI mockup.

**Status:** Phase 1 (local player), Phase 2 (streaming), Phase 3 (customisation) and Phase 4 (Jellyfin / Navidrome) built. Phase 5: Linux done (see below); macOS next.
Data and saved sign-ins still live under the internal ID `com.resonance.player` (kept so nothing is lost after the rename).
**Installing:** see [INSTALL.md](INSTALL.md) (step by step, for anyone). A friendly one-page version is in [docs/install-guide.html](docs/install-guide.html).
Hands-on checks for Windows (your music, DAC and accounts): [docs/WINDOWS-CHECKLIST.md](docs/WINDOWS-CHECKLIST.md).

## Preview

![The start page: pick Local library, My server, YouTube Music, Spotify, Apple Music or SoundCloud](docs/screenshots/1-start-page.png)

| | |
|---|---|
| ![Local library: album grid, now playing and the queue](docs/screenshots/2-local-library.png) | ![Equalizer: presets, live curve and 10-band sliders](docs/screenshots/3-equalizer.png) |
| **Local library:** albums, now playing and the queue | **Equalizer:** 11 presets, a live curve and 10 bands |
| ![My server: a Navidrome album streaming with its own queue](docs/screenshots/4-my-server.png) | |
| **My server:** Jellyfin or Navidrome, in its own purple workspace | |

*Screenshots use the built-in demo data.*

## What works (Phase 1)
- **Library:** multiple music folders, fast parallel incremental scan, folder watching, tags and cover art,
  instant full-text search (accent-insensitive, partial words), albums/artists/tracks/recently added.
- **Playback:** gapless (sample-exact), ReplayGain (album/track, pre-amp, clip prevention), 10-band EQ,
  crossfade (never inside an album), high-quality resampling, and **bit-perfect WASAPI exclusive** output.
- **Queue and playlists:** play next / add to queue / reorder / shuffle / repeat; playlists with M3U/M3U8 import and export.
- **Windows:** media keys and the system media flyout (title, artist, cover, controls); session restore.

## Streaming (Phase 2)
- **Spotify:** browse + remote-control the Spotify app (Web API). Needs Premium and your own developer Client ID (`src-tauri/spotify.local.json`).
- **YouTube:** your playlists, liked videos and search, played in YouTube's official player driven by Pulse (Data API). Needs a Google Cloud Desktop OAuth client (`src-tauri/youtube.local.json`, Google's downloaded file works as-is). The YouTube Music website is also available as a tab.
- **Apple Music:** Apple's web player inside Pulse (full API integration would need the Apple Developer Program).
- One source plays at a time; credentials live only in the OS credential store (Windows Credential Manager, or the Secret Service on Linux).

## Customisation (Phase 3)
- Themes (Dark, OLED, Midnight, Slate, Warm, Light), accent colours or accent from album art, fonts, interface size, corner roundness, background glow; theme import/export.
- Show/hide and resize panels, layout presets (Ctrl+1..4), rebindable shortcuts.
- Mini player (Ctrl+M) and taskbar thumbnail buttons.

## My server (Phase 4)
- **Jellyfin** and **Subsonic-compatible** servers (Navidrome, Gonic, Airsonic…): sign in, browse albums, artists and playlists, and search.
- Music streams into Pulse's own engine at original quality (no transcoding): gapless, ReplayGain, EQ and bit-perfect output all apply.
- The server has its **own player and queue**, separate from local files. Starting one pauses the other (in exclusive mode the audio device is released).
- Jellyfin keeps only a sign-in token; Subsonic keeps the password (needed to sign each request with a fresh salted hash). Both live only in the OS credential store (Windows Credential Manager, or the Secret Service on Linux). Cover art is fetched by the Rust side, so no credentials reach the web view.
- Plain http to an internet address shows a warning and needs your confirmation.

## Stack
- **Tauri 2** shell (system WebView2, small install)
- **Rust** core (`src-tauri/`): library (SQLite + FTS5), audio engine (symphonia, rubato, cpal, WASAPI), OS integration
- **SvelteKit 3 + Svelte 5 + TypeScript** UI (`src/`), built as a static SPA

```
src-tauri/src/
  library/   tags, db (SQLite/FTS5), scanner, watcher, playlists
  audio/     decoder, resample, dsp, renderer (gapless/crossfade), output (cpal/WASAPI), engine (thread)
  player/    queue, controller, media (Windows overlay + media keys)
  app.rs, commands.rs, settings.rs
src/lib/     api.ts (typed IPC), state.svelte.ts, components/, views/, mock.ts (dev-only fake backend)
```

## Linux
- Same app and UI, built on WebKitGTK. Packages: `.deb`, `.rpm` and AppImage (`npm run tauri build`), or `scripts/install-linux.sh` to build and install for your user (Arch etc.).
- Audio through cpal/ALSA (works with PipeWire and PulseAudio). Bit-perfect exclusive mode is Windows-only for now, so the option is hidden.
- Media keys and desktop media controls via MPRIS. Sign-ins in the Secret Service (KDE Wallet / GNOME Keyring).
- Web players (YouTube Music, SoundCloud, Apple Music) are muted/paused and detected through WebKitGTK. Apple Music's protected audio may not play.
- Debugging: `PULSE_WEB_CONSOLE=1 pulse-music-player` prints the web view's console to the terminal.
- Prerequisites: `webkit2gtk-4.1`, `gtk3`, `alsa-lib` (dev packages on Debian/Fedora: see the Tauri Linux prerequisites), Node.js, Rust.
- Data: `~/.local/share/com.resonance.player/` (library, covers) and `~/.config/com.resonance.player/` (settings).

## Prerequisites (Windows)
- Node.js LTS, Rust (stable), Visual Studio 2022 C++ build tools, WebView2 (included with Windows 11)

## Commands
| Command | What it does |
|---|---|
| `scripts\with-vs2022.cmd <command>` | Run a build command with the VS 2022 C++ tools (needed while a partial Visual Studio 18 install is present) |
| `npm install` | Install UI dependencies |
| `npm run tauri dev` | Run the app with hot reload |
| `npm run tauri build` | Build a Windows installer (NSIS) |
| `npm run dev` | UI only in a browser, with a fake backend and demo data (for UI work) |
| `npm test` | UI unit tests (Vitest) |
| `npm run test:rust` | Rust unit, integration and engine tests |
| `npm run test:all` | Type check, then all tests |
| `cargo test --test engine real_device -- --ignored` | Play 1 s through your real sound card (in `src-tauri/`) |
| `cargo run --example make_demo_library -- <folder>` | Create a demo library of tagged test tones (in `src-tauri/`) |

## Where data lives
- Library database and cover-art cache: `%LOCALAPPDATA%\com.resonance.player\`
- Settings and last session: `%APPDATA%\com.resonance.player\`

## Rules this project follows
- Each streaming service lives in its own section with its own queue and player. Content and audio are never mixed.
- Official APIs only: no scraping, unofficial APIs, downloading or DRM bypass.
- No secrets in code or Git. Tokens go in the OS credential store (Windows Credential Manager / Secret Service).
- Your music files are only read, never modified.
