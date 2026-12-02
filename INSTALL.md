# Installing Pulse Music Player

A friendly, step-by-step guide. No technical knowledge needed. Takes about 2 minutes.

**You need:** a Windows 10 or Windows 11 PC (64-bit) and an internet connection for the first install.

**On Linux?** Skip to [Installing on Linux](#installing-on-linux) at the end.

---

## Step 1: Get the installer

Download the **Pulse Music Player installer** (the file ending in `x64-setup.exe`, about 5 MB), from the link or file your friend sent you, or from the
[Releases page on GitHub](https://github.com/danny19862025/pulse-music-player/releases).

Save it anywhere, for example your **Downloads** folder.

## Step 2: Run it

Double-click the file.

### "Windows protected your PC"?

This blue window is normal for apps from small developers that haven't paid for a code-signing certificate.

1. Click **More info**.
2. Click **Run anyway**.

> Only do this for a file you got from someone you trust.

## Step 3: Install

The installer opens. Click **Next** and then **Install**. **You don't need an administrator password**, because Pulse installs just for your
Windows account.

If your PC is missing Microsoft's **WebView2** component (rare on Windows 11), the installer downloads it for you.

When it's done, leave **Run Pulse Music Player** ticked and click **Finish**.

## Step 4: First start

Pulse opens on the **start page**, where the Pulse logo dances. Pick where you want to listen:

| Card | What it is | What you need |
|---|---|---|
| **Local library** | Music files on your PC (MP3, FLAC, AAC, ALAC, WAV, Ogg, Opus…) | Nothing, just your music |
| **My server** | Your own Jellyfin or Navidrome server | Its address, username and password |
| **YouTube Music** | YouTube Music inside Pulse | A Google account (Premium optional) |
| **Spotify** | Control Spotify from Pulse | Spotify **Premium** and a one-time setup (below) |
| **Apple Music** | Apple's web player inside Pulse | An Apple Account (subscription for full songs) |
| **SoundCloud** | SoundCloud's website inside Pulse | Nothing (sign in to see your likes) |

Music keeps playing in the bar at the bottom while you switch. Click **Switch platform** (top left), or the logo, to go back to the start page.

## Step 5: Add your music (Local library)

1. Click **Settings & EQ** (bottom left).
2. Under **Music folders**, click **＋ Add folder** and choose your music folder, for example `Music`.
3. Pulse scans it (you'll see the progress in the sidebar) and your albums appear with their covers.

New songs you copy into that folder show up by themselves within a few seconds.

## Step 6: Connect your other services (optional)

### YouTube Music
Open **YouTube Music**, then **YouTube Music website** in the sidebar. Click **Sign in** (top right) and use your Google account.

> The **Playlists / Liked / Search** pages use YouTube's own player and need a one-time Google Cloud setup that the app explains. The website
> page works straight away.

### Apple Music and SoundCloud
Open the card and click **Sign in** on the site. Pulse never sees your password, because you type it on Apple's or SoundCloud's own page.

### My server (Jellyfin / Navidrome)
Open **My server**, choose the server type, then type its address (for example `http://192.168.1.10:4533`), your username and password, and
click **Connect**. No server? Try Navidrome's public demo: address `https://demo.navidrome.org`, username `demo`, password `demo`.

### Spotify (Premium only)
Spotify only lets registered apps sign in, so there's a free one-time setup:

1. Go to the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) and log in.
2. Click **Create app**. Any name works, for example "Pulse (personal)".
3. Under **Redirect URIs**, add exactly `http://127.0.0.1:43821/callback`.
4. Tick **Web API**, accept the terms and save. Copy the **Client ID**.
5. In Pulse, open **Spotify** and then **Advanced: Client ID**. Paste the ID, click **Use this ID**, then **Sign in with Spotify**.

Keep the Spotify app open (on this PC or your phone). Pulse controls it.

## Handy keys

| Key | Does |
|---|---|
| **Space** | Play / pause |
| **Ctrl + →** / **Ctrl + ←** | Next / previous track |
| **→** / **←** | Skip forward / back 5 seconds |
| **Ctrl + F** | Search |
| **Ctrl + M** | Mini player (small window that stays on top) |
| **Ctrl + ,** | Settings |

Your keyboard's media keys work too. You can change any shortcut in **Settings → Shortcuts**.

## Make it yours

**Settings & EQ** has:

- **Appearance:** themes, colours, fonts and size.
- **Layout:** show, hide and resize the panels.
- **Library & audio:** a 10-band equaliser, volume levelling and crossfade, plus **bit-perfect output** for a USB DAC.

## Something wrong?

| Problem | Try this |
|---|---|
| Can't find Pulse after installing | Press the **Windows key**, type **Pulse**, press **Enter**. Right-click it to **Pin to taskbar**. |
| A song won't play | The file may be damaged or in an unusual format. Try another file. |
| No sound | Check the volume slider (bottom right) and **Settings → Output**. Turn off **Bit-perfect output** if another app needs the speakers. |
| Spotify sign-in fails | Check that the Redirect URI is exactly `http://127.0.0.1:43821/callback`, and close any other app that uses Spotify sign-in. |
| A website section is blank | Check your internet connection. Then click **Sign out** in that section (it clears its saved data) and sign in again. |

## Uninstall

Open **Settings → Apps → Installed apps**, find **Pulse Music Player**, then click **⋯ → Uninstall**.

Your library list and settings stay in `%LOCALAPPDATA%\com.resonance.player` and `%APPDATA%\com.resonance.player`, in case you reinstall.
Delete those folders too if you want everything gone.

---

**Privacy:** Pulse has no account, no ads and no tracking. Your passwords and sign-ins stay on your PC (in Windows Credential Manager or inside
each service's own sign-in page).

---

## Installing on Linux

Pulse runs on 64-bit Linux with a desktop such as KDE Plasma or GNOME (Wayland or X11).
From the [Releases page](https://github.com/danny19862025/pulse-music-player/releases), pick the file that fits your system:

| Your system | File | How to install |
|---|---|---|
| Ubuntu, Debian, Linux Mint, Pop!_OS | `..._amd64.deb` | Double-click it, or run `sudo apt install ./<file>.deb` |
| Fedora, openSUSE | `...x86_64.rpm` | Double-click it, or run `sudo dnf install ./<file>.rpm` |
| Anything else (including Arch) | `..._amd64.AppImage` | Right-click → **Properties → Permissions → Allow executing**, then double-click it |

**Arch Linux, or building it yourself:** install `webkit2gtk-4.1`, `nodejs`, `npm` and Rust, then from the project folder run
`scripts/install-linux.sh`. It builds Pulse and adds **Pulse Music Player** to your app menu (no root needed).
Run it again to update, or `scripts/install-linux.sh --uninstall` to remove it.

What's different on Linux:
- Sign-ins are kept in your system keyring (KDE Wallet or GNOME Keyring). The first time, your desktop may ask you to create or unlock it;
  Pulse waits until you answer.
- Media keys and your desktop's media controls work (MPRIS).
- **Bit-perfect (exclusive) output** is Windows-only for now. Normal output works with PipeWire, PulseAudio or ALSA.
- **Apple Music** may not play inside Pulse: Linux's web engine can't play Apple's protected audio. Browsing and signing in still work.
- No taskbar thumbnail buttons (that's a Windows feature); use the player bar, media keys or your desktop's media widget instead.

Your library and settings live in `~/.local/share/com.resonance.player` and `~/.config/com.resonance.player`.
