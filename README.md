# Resonance

A customisable desktop music player. Windows first, Linux and macOS later.
See [docs/PLAN.md](docs/PLAN.md) for the full plan and [docs/mockup.html](docs/mockup.html) for the UI mockup.

**Status:** Phase 1 (local library and player) complete. Next: Phase 2, customisation.
Manual checks for your own music and DAC: [docs/PHASE1-CHECKLIST.md](docs/PHASE1-CHECKLIST.md).

## What works (Phase 1)
- **Library:** multiple music folders, fast parallel incremental scan, folder watching, tags and cover art,
  instant full-text search (accent-insensitive, partial words), albums/artists/tracks/recently added.
- **Playback:** gapless (sample-exact), ReplayGain (album/track, pre-amp, clip prevention), 10-band EQ,
  crossfade (never inside an album), high-quality resampling, and **bit-perfect WASAPI exclusive** output.
- **Queue and playlists:** play next / add to queue / reorder / shuffle / repeat; playlists with M3U/M3U8 import and export.
- **Windows:** media keys and the system media flyout (title, artist, cover, controls); session restore.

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

## Prerequisites (Windows)
- Node.js LTS, Rust (stable), Visual Studio 2022 C++ build tools, WebView2 (included with Windows 11)

## Commands
| Command | What it does |
|---|---|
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
- No secrets in code or Git. Tokens go in Windows Credential Manager.
- Your music files are only read, never modified.
