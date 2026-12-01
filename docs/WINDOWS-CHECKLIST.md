# Windows — hands-on checklist

Automated tests cover the logic (113 Rust tests, 13 UI tests, plus fake Spotify,
YouTube, Navidrome and Jellyfin servers). These checks need your ears, your DAC,
your accounts or real files. Tick them off in the installed app.

## Install
- [ ] Run `Pulse Music Player_0.1.0_x64-setup.exe`. It installs without asking for admin rights.
      (Windows SmartScreen may warn because the installer isn't code-signed: **More info → Run anyway**.)
- [ ] Start menu → **Pulse Music Player** opens the app with the Pulse icon in the taskbar.
- [ ] Settings → Apps → Installed apps → Pulse Music Player → Uninstall removes it. Your library and settings stay in
      `%LOCALAPPDATA%\com.resonance.player` and `%APPDATA%\com.resonance.player`.

## Library
- [ ] Settings → Add folder → choose your music folder. The scan progress shows in the sidebar.
- [ ] Albums show their cover art. Albums without art get a coloured placeholder.
- [ ] Add, rename or delete a file in that folder while the app is running. It updates within about 5 s.
- [ ] Search finds tracks by partial words across artist/album/title (e.g. "beat abb").
- [ ] A network/NAS folder scans. If file watching doesn't pick up changes there, use **Rescan now**.

## Playback
- [ ] Play a live or continuous album (e.g. a DJ mix, *Dark Side of the Moon*): **no gap or click** between tracks.
- [ ] Seek by dragging the bar; arrow keys jump ±5 s.
- [ ] Media keys on your keyboard play/pause/skip, even when the app isn't focused.
- [ ] The Windows volume flyout (press a volume key) shows the track, artist and cover with working buttons.
- [ ] Close and reopen the app: the queue and position are restored (paused).

## Sound processing (shared mode)
- [ ] ReplayGain **Album**: loud and quiet albums play at similar levels; quiet/loud songs within an album keep their difference.
- [ ] EQ presets audibly change the sound; **Flat**/off sounds identical to before.
- [ ] Crossfade 4–6 s between tracks from *different* albums; never within an album.

## Bit-perfect (exclusive mode)
- [ ] Settings → Output → tick **Bit-perfect output**. The player bar shows **BIT-PERFECT** and the volume slider is disabled.
- [ ] Your DAC's display (if it has one) shows each file's own rate (44.1 / 48 / 96 kHz…).
- [ ] Another app can't play sound while Pulse is playing (expected in exclusive mode).
- [ ] Switching between files with different sample rates leaves a short gap (expected: the DAC must re-lock).
- [ ] Start a YouTube or Spotify track while local music plays in exclusive mode: local music pauses and the
      other source can be heard (Pulse lets go of the device). Press play again: local music continues where it stopped.

## Customisation
- [ ] Settings → Appearance: each theme, accent and font applies immediately; **Accent from album art** follows the cover.
- [ ] Interface size changes everything crisply; it's kept after a restart.
- [ ] Settings → Layout: hide/show and resize the side panels; save a preset and switch with Ctrl+1..4.
- [ ] Settings → Shortcuts: rebind a key; a clash with another action is refused with a message.
- [ ] **Ctrl+M** opens the mini player. Its buttons and seek bar control whichever source is playing; it stays on top.
- [ ] Hover the taskbar icon: ⏮ ⏯ ⏭ buttons appear under the preview and work; ⏯ shows the right icon.

## Streaming sources (each in its own section, one plays at a time)
- [ ] **Spotify** (needs Premium): Sign in → your playlists appear; play one → it plays in the Spotify app, controlled from Pulse.
- [ ] **YouTube** (needs `src-tauri\youtube.local.json`, see the YouTube screen): Sign in with Google → playlists, liked videos and search; tracks play in YouTube's player in the right panel.
- [ ] **YouTube Music website** tab, **Apple Music** and **SoundCloud**: the site loads inside Pulse; signing in works; music plays.
- [ ] While a website is playing, starting local music mutes it; the sidebar badge shows **muted**.
- [ ] Media keys control the active source (Spotify and local; the websites handle their own).

## My server (Jellyfin / Navidrome)
- [ ] My server → connect (try `https://demo.navidrome.org`, user `demo`, password `demo` if you have no server).
- [ ] Albums, artists, playlists and search load, with covers.
- [ ] Play an album: no gap between tracks; the player bar shows the file's format (e.g. FLAC 16/44.1).
- [ ] The right panel says **server queue**; your local queue is untouched when you switch back.
- [ ] Disconnect → the sign-in form returns; Windows Credential Manager no longer has a `com.resonance.player` entry for `server:`.
- [ ] A plain `http://` internet address shows the warning and only connects after you tick the box.

## Known limitations
- The installer isn't code-signed (needs a paid certificate), so SmartScreen warns on first run.
- 32-bit integer source files are played at 24-bit precision in bit-perfect mode.
- Gapless across a sample-rate change (in shared mode) is seamless; in exclusive mode it can't be (see above).
- The Windows media flyout shows local-library tracks only. Media keys still control your server, Spotify and the
  websites, but the flyout doesn't show what they're playing yet.
