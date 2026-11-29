# Phase 1 — manual checklist

Automated tests cover the logic (55 Rust tests and 6 UI tests). These checks need your ears, your DAC or real files.
Tick them off with your own library.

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
- [ ] Another app can't play sound while Resonance is playing (expected in exclusive mode).
- [ ] Switching between files with different sample rates leaves a short gap (expected: the DAC must re-lock).

## Known limitations of Phase 1
- No taskbar thumbnail buttons yet (the media flyout and keys cover the same controls). Planned for Phase 2 with the mini player.
- 32-bit integer source files are played at 24-bit precision in bit-perfect mode.
- Gapless across a sample-rate change (in shared mode) is seamless; in exclusive mode it can't be (see above).
