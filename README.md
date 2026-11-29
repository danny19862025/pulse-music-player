# Resonance

A customisable desktop music player. Windows first, Linux and macOS later.
See [docs/PLAN.md](docs/PLAN.md) for the full plan and [docs/mockup.html](docs/mockup.html) for the UI mockup.

**Status:** Phase 0 (project skeleton) complete. Next: Phase 1, the local library and player.

## Stack
- **Tauri 2** shell (system WebView2, small install)
- **Rust** core (`src-tauri/`): library, audio engine, OS integration
- **SvelteKit 3 + Svelte 5 + TypeScript** UI (`src/`), built as a static SPA

## Prerequisites (Windows)
- Node.js LTS, Rust (stable), Visual Studio 2022 C++ build tools, WebView2 (included with Windows 11)

## Commands
| Command | What it does |
|---|---|
| `npm install` | Install UI dependencies |
| `npm run tauri dev` | Run the app with hot reload |
| `npm run tauri build` | Build a Windows installer (NSIS) |
| `npm test` | UI unit tests (Vitest) |
| `npm run test:rust` | Rust unit and IPC integration tests |
| `npm run test:all` | Type check, then all tests |

## Rules this project follows
- Each streaming service lives in its own section with its own queue and player. Content and audio are never mixed.
- Official APIs only: no scraping, unofficial APIs, downloading or DRM bypass.
- No secrets in code or Git. Tokens go in Windows Credential Manager.
