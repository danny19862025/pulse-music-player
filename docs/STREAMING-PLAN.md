# Phase 2 — Streaming services (plan for approval)

Status: **awaiting approval**. Decided 2026-11-29:

- Spotify uses **remote control** (Spotify Connect).
- **YouTube** gets an official embedded player.
- **Amazon Music** is parked.
- Streaming comes **before** customisation.

## 1. Ground rules (enforced in code, not just intent)

| Rule | How |
|---|---|
| Each service is separate | Each source has its own module, sidebar section, queue, player state and now-playing view. There is no shared queue type and no cross-service playlists. |
| Never mix audio | Only one source plays at a time. Starting a source **pauses all others** (an "active source" arbiter in the core). Streamed audio never passes through our engine, EQ or DSP. |
| Official APIs only | Spotify Web API, Apple MusicKit JS and the YouTube IFrame Player + Data API v3. No scraping, unofficial APIs, downloading, caching of streamed audio, or DRM workarounds. |
| No hardcoded secrets | Client IDs and keys are entered by you in Settings. Tokens and private keys are stored in **Windows Credential Manager** (`keyring` crate), never in files, logs or Git. OAuth uses **PKCE** with a loopback redirect, so no client secret is shipped. |
| Respect each service's terms | Show attribution and logos as required, keep the YouTube player visible (no audio-only), and don't use one service's data to drive another. |

## 2. Architecture

```
core:  sources/  ┬─ local      (Phase 1 engine, unchanged)
                 ├─ spotify    (Web API client → controls the Spotify app)
                 ├─ apple      (MusicKit JS in its own isolated window)
                 └─ youtube    (IFrame player in its own isolated window)
       arbiter   — one active source; activating one pauses the rest
       secrets   — Credential Manager wrapper (get/set/delete per service)
       oauth     — PKCE + loopback redirect (http://127.0.0.1:<port>/callback)
UI:    one sidebar section per source; the player bar shows the *active* source
```

Apple Music and YouTube run in **separate webview windows** with their own minimal permissions. They cannot call the local-library commands, and the main UI only receives play-state events from them.

## 3. Services

### Spotify: remote control *(works on Windows, Linux and macOS)*
- Browse your playlists, saved albums and tracks, and search, using the Web API.
- Play, pause, skip, seek, volume, shuffle and repeat are commands to the **Spotify app** (desktop, phone or speaker). Audio comes from that device, so no DRM is needed in Resonance.
- Pick the target device in the Spotify section.
- **Needs:** Spotify Premium. If the Spotify app isn't running, Resonance tells you to open it.

### Apple Music: MusicKit JS *(risk: DRM)*
- Browse your library and playlists, search the catalogue, and play full tracks inside Resonance's Apple window.
- **Risk:** playback needs Widevine DRM inside WebView2. I'll test this **before** building (see §5). If it fails, the fallback is browse and search in Resonance with an "Open in Apple Music" link. There's no way to remote-control Apple's Windows app.
- **Needs:** an Apple Music subscription, plus an Apple Developer Program membership to create a MusicKit key (.p8). The key stays in Credential Manager, and Resonance uses it to sign the developer token on your PC.

### YouTube: official embedded player *(not YouTube Music)*
- Search YouTube and open your YouTube playlists (Data API v3), then play them in YouTube's own embedded player, shown as video as the terms require.
- **Risk:** YouTube's embed can refuse to play inside desktop webviews ("Error 153"). I'll test it first, and if needed host the player in a window with a proper web origin.
- **Needs:** a free Google Cloud project with an API key for search, plus an OAuth "Desktop app" client to read your playlists.

### Amazon Music: parked
The Web API is a closed beta. It gets revisited only if Amazon opens access or approves an application from you.

## 4. Things only you can do (I'll give step-by-step instructions when we get there)

| Service | Your steps | Cost |
|---|---|---|
| Spotify | Create an app at developer.spotify.com, add the redirect URI `http://127.0.0.1:43821/callback`, and paste the **Client ID** into Resonance | Free (Premium needed to play) |
| Apple Music | Join the Apple Developer Program and create a MusicKit key, then paste the Key ID and Team ID and choose the .p8 file | About $99/yr + subscription |
| YouTube | Create a Google Cloud project, enable YouTube Data API v3, create an API key and a Desktop OAuth client | Free |

I won't create accounts, enter passwords or accept terms on your behalf. Sign-ins happen in your browser or in the service's own login page.

## 5. Build order (each step: build, test, explain, commit, then your OK)

| Step | Scope | Done when |
|---|---|---|
| **2a. Foundation** | Source arbiter, Credential Manager secrets, PKCE/loopback OAuth helper, sidebar sections, "Connect" screens | Unit tests: arbiter pauses others; tokens never written to disk; OAuth state/PKCE verified |
| **2b. Spotify** | Login, library, search, devices, playback control, player bar for Spotify | Mocked-API tests, plus a live check with your account |
| **2c. Spike** | Throwaway test of Widevine in WebView2 and the YouTube embed in a Tauri window | A clear yes/no for each, with evidence |
| **2d. Apple Music** | Full playback if the spike passes, otherwise browse + "Open in Apple Music" | Live check with your account |
| **2e. YouTube** | Search, playlists and the embedded player window | Live check |

Customisation (themes, layouts, mini player, taskbar buttons) and Jellyfin/Navidrome follow after streaming.
