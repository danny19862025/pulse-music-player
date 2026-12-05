# Installing Pulse Music Player

The complete guide for **Windows** and **Linux**: which file to download, how to install it, update it and remove it, first steps, and what
to do if something goes wrong. No technical knowledge needed for the normal install. Building from source is at the end, for people who
want it.

**Downloads:** [github.com/danny19862025/pulse-music-player/releases/latest](https://github.com/danny19862025/pulse-music-player/releases/latest)

## Contents

1. [Which file do I need?](#1-which-file-do-i-need)
2. [What your computer needs](#2-what-your-computer-needs)
3. [Windows](#3-windows): [install](#31-install), [first start](#32-first-start), [update](#33-update), [uninstall](#34-uninstall),
   [silent install](#35-silent-install-for-it-admins), [where your data lives](#36-where-your-data-lives)
4. [Linux](#4-linux): [Ubuntu / Debian / Mint](#41-ubuntu-debian-linux-mint-pop_os-deb), [Fedora / openSUSE](#42-fedora-opensuse-rpm),
   [any distro (AppImage)](#43-any-distribution-appimage), [Arch](#44-arch-linux-and-manjaro), [build and install from source](#45-build-and-install-from-source),
   [what's different on Linux](#46-whats-different-on-linux), [where your data lives](#47-where-your-data-lives)
5. [First steps (both systems)](#5-first-steps-both-systems)
6. [Troubleshooting](#6-troubleshooting)
7. [Building from source on Windows](#7-building-from-source-on-windows)

---

## 1. Which file do I need?

Open the [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest), scroll to **Assets**, and download the one
file that matches your computer:

| Your computer | Download the file ending in | Size |
|---|---|---|
| **Windows 10 / 11** | `x64-setup.exe` | about 5 MB |
| **Ubuntu, Debian, Linux Mint, Pop!_OS, Zorin, elementary** | `_amd64.deb` | about 6 MB |
| **Fedora, openSUSE, Nobara, RHEL-based** | `.x86_64.rpm` | about 6 MB |
| **Any other Linux** (Arch, Manjaro, Void, Solus…) or if you're unsure | `_amd64.AppImage` | about 80 MB |

GitHub shows spaces in file names as dots, for example `Pulse.Music.Player_0.2.0_x64-setup.exe`. That's normal.

## 2. What your computer needs

| | Windows | Linux |
|---|---|---|
| **System** | Windows 10 (version 1809 or newer) or Windows 11, 64-bit | 64-bit (x86_64) with a desktop such as GNOME, KDE Plasma, Cinnamon or Xfce; Wayland or X11. Ubuntu 22.04 / Debian 12 / Fedora 38 or newer |
| **Web engine** | Microsoft **WebView2** (built into Windows 11; the installer adds it on Windows 10 if missing) | **WebKitGTK 4.1** (installed automatically by the `.deb` and `.rpm`; included in the AppImage) |
| **Sound** | Any speakers, headphones or USB DAC | PipeWire, PulseAudio or ALSA |
| **Sign-ins** | Windows Credential Manager (built in) | A system keyring: GNOME Keyring or KDE Wallet |
| **Disk space** | About 20 MB, plus your library's cover cache | About 25 MB (AppImage: about 80 MB) |
| **Admin rights** | Not needed | Needed for `.deb` / `.rpm` only (not for AppImage or a source install) |

An internet connection is needed for the first install on Windows 10 without WebView2, for streaming services, and for **My server** if it isn't
on your home network.

---

## 3. Windows

### 3.1 Install

1. **Download** the file ending in `x64-setup.exe` from the [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest),
   or use the file a friend sent you. Save it anywhere, for example **Downloads**.
2. **Double-click** it.
3. **"Windows protected your PC"?** This blue SmartScreen window appears because Pulse isn't code-signed yet (a paid certificate). Click
   **More info**, then **Run anyway**.
   > Only do this for a file from the official releases page or from someone you trust.
4. The installer opens. Click **Next**, then **Install**. **No administrator password is needed**, because Pulse installs just for your
   Windows account, into `C:\Users\<you>\AppData\Local\Pulse Music Player`.
5. On Windows 10 without WebView2, the installer downloads and installs it automatically (about 2 minutes).
6. Leave **Run Pulse Music Player** ticked and click **Finish**.

Pulse is now in the **Start menu** as **Pulse Music Player**. To keep it handy, right-click it there and choose **Pin to taskbar** or
**Pin to Start**.

### 3.2 First start

Pulse opens on its start page: the Pulse logo dances, and you pick where to listen. See [First steps](#5-first-steps-both-systems).

### 3.3 Update

1. In Pulse, open **About** (bottom of the sidebar) and click **Check for updates**.
2. If a newer version is available, click **Releases ↗** and download its `x64-setup.exe`.
3. Close Pulse and run the new installer. It replaces the old version. **Your library, playlists, settings and sign-ins are kept.**

### 3.4 Uninstall

1. Open **Settings → Apps → Installed apps** (Windows 10: **Settings → Apps → Apps & features**).
2. Find **Pulse Music Player**, click **⋯** (or the entry), then **Uninstall**.

The uninstaller keeps your library list, settings and sign-ins in case you come back. To remove everything as well:

- Delete the folders `%LOCALAPPDATA%\com.resonance.player` and `%APPDATA%\com.resonance.player` (paste each into the File Explorer address bar).
- Open **Credential Manager → Windows Credentials** and remove the entries starting with `com.resonance.player`.

Your music files are never touched.

### 3.5 Silent install (for IT admins)

The installer accepts NSIS switches:

```powershell
& ".\Pulse Music Player_0.2.0_x64-setup.exe" /S
```

`/S` installs silently for the current user. Silent uninstall:

```powershell
& "$env:LOCALAPPDATA\Pulse Music Player\uninstall.exe" /S
```

### 3.6 Where your data lives

| What | Where |
|---|---|
| The program | `%LOCALAPPDATA%\Pulse Music Player\Pulse Music Player.exe` |
| Library database and cover cache | `%LOCALAPPDATA%\com.resonance.player\` |
| Settings and your last queue | `%APPDATA%\com.resonance.player\` (**About → Open settings folder** opens it) |
| Website sign-ins (YouTube Music, Apple Music, SoundCloud) | `%LOCALAPPDATA%\com.resonance.player\webapps\` |
| Passwords and tokens (Spotify, YouTube, My server) | Windows Credential Manager |

(The folders still use the internal name `com.resonance.player`, so nothing was lost when the app was renamed.)

---

## 4. Linux

Pick **one** of the methods below. The `.deb` and `.rpm` add Pulse to your app menu and pull in everything it needs. The AppImage runs
anywhere without installing.

### 4.1 Ubuntu, Debian, Linux Mint, Pop!_OS (.deb)

**With the mouse:**

1. Download the file ending in `_amd64.deb` from the [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest).
2. Double-click it. It opens in **App Center / Software / Software Manager / Eddy**. Click **Install** and enter your password.

**With the terminal** (works everywhere, and shows any problems clearly):

```bash
cd ~/Downloads
sudo apt update
sudo apt install ./Pulse*Music*Player*_amd64.deb
```

Start it from your app menu (**Pulse Music Player**) or by running `pulse-music-player`.

- **Update:** download the newer `.deb` and run the same `sudo apt install ./…deb` command. Your data is kept.
- **Uninstall:** find the package name with `apt list --installed 2>/dev/null | grep -i pulse`, then run
  `sudo apt remove <that-name>`.

### 4.2 Fedora, openSUSE (.rpm)

1. Download the file ending in `.x86_64.rpm` from the [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest).
2. Double-click it to open **Software / Discover** and click **Install**, or use the terminal:

```bash
cd ~/Downloads
# Fedora / Nobara / RHEL-based
sudo dnf install ./Pulse*Music*Player*.x86_64.rpm
# openSUSE
sudo zypper install ./Pulse*Music*Player*.x86_64.rpm
```

The package isn't signed, so `zypper` may ask you to confirm. Answer **i** (ignore).

- **Update:** install the newer `.rpm` the same way.
- **Uninstall:** find the name with `rpm -qa | grep -i pulse`, then `sudo dnf remove <name>` (openSUSE: `sudo zypper remove <name>`).

### 4.3 Any distribution (AppImage)

An AppImage is a single file that contains Pulse and the libraries it needs. Nothing is installed and no password is needed.

1. Download the file ending in `_amd64.AppImage` from the [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest).
2. Make it runnable: right-click it, choose **Properties → Permissions**, and tick **Allow executing file as program**. Or use the terminal:

   ```bash
   chmod +x ~/Downloads/Pulse*Music*Player*.AppImage
   ```

3. Double-click it (or run `~/Downloads/Pulse*Music*Player*.AppImage`).

**If it doesn't start** and the terminal mentions `libfuse.so.2`, install FUSE 2:

| System | Command |
|---|---|
| Ubuntu 22.04, Debian 12, Mint 21 | `sudo apt install libfuse2` |
| Ubuntu 24.04 or newer, Mint 22 | `sudo apt install libfuse2t64` |
| Fedora | `sudo dnf install fuse fuse-libs` |
| Arch / Manjaro | `sudo pacman -S fuse2` |

Or start it without FUSE: `./Pulse*Music*Player*.AppImage --appimage-extract-and-run`.

**App-menu entry:** AppImages don't add one by themselves. Tools like **Gear Lever** (Flathub) or **AppImageLauncher** add it for you.
Otherwise, move the file somewhere permanent, such as `~/Applications`, and start it from there.

- **Update:** download the newer AppImage and delete the old one.
- **Uninstall:** delete the file.

### 4.4 Arch Linux and Manjaro

Use the **AppImage** ([4.3](#43-any-distribution-appimage)), or build Pulse from source with the included script, which adds it to your app menu:

```bash
sudo pacman -S --needed git base-devel webkit2gtk-4.1 gtk3 librsvg libappindicator-gtk3 alsa-lib nodejs npm rustup
rustup default stable
git clone https://github.com/danny19862025/pulse-music-player.git
cd pulse-music-player
scripts/install-linux.sh
```

### 4.5 Build and install from source

This works on any distribution. It installs Pulse for your user only (no root), with an app-menu entry and icons.

**1. Install the build tools and libraries for your system:**

```bash
# Ubuntu / Debian / Mint / Pop!_OS
sudo apt update
sudo apt install -y git curl build-essential pkg-config file \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev \
  libasound2-dev libdbus-1-dev libssl-dev libxdo-dev

# Fedora
sudo dnf install -y git curl gcc gcc-c++ make pkgconf-pkg-config file \
  webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel \
  alsa-lib-devel dbus-devel openssl-devel libxdo-devel

# openSUSE
sudo zypper install -y -t pattern devel_basis
sudo zypper install -y git curl wget file webkit2gtk3-devel libopenssl-devel \
  libappindicator3-1 librsvg-devel alsa-devel dbus-1-devel

# Arch / Manjaro: see 4.4
```

**2. Install Node.js (version 22 or newer) and Rust.** If your system's Node.js is older, use [nvm](https://github.com/nvm-sh/nvm) or your
distribution's newer package. For Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

**3. Get the code and install:**

```bash
git clone https://github.com/danny19862025/pulse-music-player.git
cd pulse-music-player
scripts/install-linux.sh
```

The first build takes 5 to 15 minutes. Afterwards, Pulse is in your app menu as **Pulse Music Player**, and the `pulse-music-player`
command works (it's in `~/.local/bin`).

- **Update:** run `git pull` and then `scripts/install-linux.sh` again.
- **Uninstall:** run `scripts/install-linux.sh --uninstall`. Your library and settings are kept.

To build the `.deb`, `.rpm` and AppImage packages yourself instead, run `npm ci` and then `npm run tauri build`. The packages appear in
`src-tauri/target/release/bundle/`.

### 4.6 What's different on Linux

- **Sign-ins** are kept in your system keyring (GNOME Keyring or KDE Wallet). The first time, your desktop may ask you to create or unlock it.
  Pulse waits until you answer.
- **Media keys** and your desktop's media controls (MPRIS: the GNOME or KDE media widget) work.
- **Bit-perfect (exclusive) output** is Windows-only for now. Normal output works with PipeWire, PulseAudio and ALSA, with the equalizer,
  volume levelling and crossfade.
- **Apple Music** may not play inside Pulse, because Linux's web engine can't play Apple's protected audio. Browsing and signing in still work.
- **Taskbar thumbnail buttons** are a Windows feature. Use the player bar, the mini player (**Ctrl + M**), media keys or your desktop's media
  widget instead.

### 4.7 Where your data lives

| What | Where |
|---|---|
| Library database, cover cache and website sign-ins | `~/.local/share/com.resonance.player/` |
| Settings and your last queue | `~/.config/com.resonance.player/` (**About → Open settings folder** opens it) |
| Passwords and tokens (Spotify, YouTube, My server) | Your system keyring (search **Passwords and Keys** / **KWalletManager** for `com.resonance.player`) |

To remove everything after uninstalling, delete both folders and the keyring entries. Your music files are never touched.

---

## 5. First steps (both systems)

### Pick where to listen

Pulse opens on the **start page**. Each card is its own workspace, with its own sidebar and colour. The player bar at the bottom is shared
and keeps playing while you switch, and only one source plays at a time. Click **Switch platform**, or the logo, to come back.

| Card | What it is | What you need |
|---|---|---|
| **Local library** | Music files on your computer (MP3, FLAC, AAC, ALAC, WAV, AIFF, Ogg Vorbis, Opus, WavPack…) | Just your music |
| **My server** | Your own Jellyfin or Navidrome / Subsonic server, streamed at original quality | Its address, username and password |
| **YouTube Music** | YouTube Music inside Pulse | A Google account (Premium optional) |
| **Spotify** | Browse your library and control Spotify | Spotify **Premium** and a one-time setup (below) |
| **Apple Music** | Apple's web player inside Pulse | An Apple Account (subscription for full songs) |
| **SoundCloud** | SoundCloud's website inside Pulse | Nothing (sign in to see your likes) |

### Add your music

1. Click **Settings & EQ** (bottom of the sidebar), then the **Library & audio** tab.
2. Under **Music folders**, click **＋ Add folder** and choose your music folder. You can add several.
3. Pulse scans it (progress shows in the sidebar). Albums appear with their covers.

New, changed or deleted files are picked up automatically within a few seconds. For network folders, use **Rescan now** if changes don't show.

### Connect your services (all optional)

- **YouTube Music:** open **YouTube Music**, then **YouTube Music website** in the sidebar, and click **Sign in** on the site. The **Playlists /
  Liked / Search** pages use YouTube's official player and need a one-time Google Cloud setup that the app walks you through.
- **Apple Music and SoundCloud:** open the card and click **Sign in** on the site. You type your password on their own page, and Pulse
  never sees it. **Sign out** in the section clears its saved data.
- **My server:** choose **Navidrome / Subsonic** or **Jellyfin**, then enter the address (for example `http://192.168.1.10:4533`), username and
  password, and click **Connect**. To try it without a server, use `https://demo.navidrome.org` with username `demo` and password `demo`.
  Plain `http://` addresses on the internet show a warning, because your login would travel unencrypted.
- **Spotify (Premium only):** Spotify only lets registered apps sign in, so there's a free one-time setup:
  1. Open the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) and log in.
  2. Click **Create app**. Any name works, for example "Pulse (personal)".
  3. Under **Redirect URIs**, add exactly `http://127.0.0.1:43821/callback`.
  4. Tick **Web API**, accept the terms and save. Copy the **Client ID**.
  5. In Pulse, open **Spotify → Advanced: Client ID**, paste the ID, click **Use this ID**, then **Sign in with Spotify**.

  Keep the Spotify app open on this computer or your phone. Pulse controls it.

### Equalizer and settings

**Settings & EQ** opens on the **Equalizer**: switch it on, pick a preset (Bass Boost, Rock, Late Night…) or drag the sliders, and watch the
curve. It applies to your local library and your server. The other tabs:

- **Library & audio:** output device, volume levelling (ReplayGain), crossfade and **bit-perfect output** (Windows).
- **Appearance:** themes, colours (each platform can use its own), fonts and interface size.
- **Layout:** show, hide and resize panels, and layout presets.
- **Shortcuts:** change any keyboard shortcut.
- **About:** version, update check and links.

### Handy keys

| Key | Does |
|---|---|
| **Space** | Play / pause |
| **Ctrl + →** / **Ctrl + ←** | Next / previous track |
| **→** / **←** | Skip forward / back 5 seconds |
| **Ctrl + ↑** / **Ctrl + ↓** | Volume up / down |
| **S** / **R** | Shuffle / repeat |
| **Ctrl + F** | Search |
| **Ctrl + M** | Mini player (small window that stays on top) |
| **Ctrl + B** / **Ctrl + J** | Hide or show the sidebar / the right panel |
| **Ctrl + 1…4** | Switch layout preset |
| **Ctrl + ,** | Settings |

Your keyboard's media keys work too, even when Pulse isn't in front.

---

## 6. Troubleshooting

### Windows

| Problem | Try this |
|---|---|
| "Windows protected your PC" | Click **More info → Run anyway** ([3.1](#31-install)). |
| Can't find Pulse after installing | Press the **Windows key**, type **Pulse**, press **Enter**. Right-click it to **Pin to taskbar**. |
| The window is blank or white | Install or repair Microsoft **WebView2 Runtime** (search for "WebView2 Runtime download" on microsoft.com), then restart Pulse. |
| No sound | Check the volume slider (bottom right) and **Settings & EQ → Library & audio → Output**. Turn off **Bit-perfect output** if another app needs the speakers. |
| Antivirus blocks the installer | It's unsigned, so some antivirus tools are cautious. Download it again only from the official releases page, then allow it. |

### Linux

| Problem | Try this |
|---|---|
| `.deb` / `.rpm` says dependencies are missing | Install with the terminal command in [4.1](#41-ubuntu-debian-linux-mint-pop_os-deb) or [4.2](#42-fedora-opensuse-rpm); `apt` and `dnf` fetch them. Your system must have WebKitGTK **4.1** (Ubuntu 22.04 / Fedora 38 or newer). |
| AppImage doesn't open | Make it executable ([4.3](#43-any-distribution-appimage)) and install FUSE 2, or run it with `--appimage-extract-and-run`. |
| Window is blank, black or flickers (often NVIDIA) | Start it with `WEBKIT_DISABLE_DMABUF_RENDERER=1 pulse-music-player` (AppImage: put the same variable before the AppImage path). If that helps, add it to the app-menu entry's command. |
| Sign-in doesn't stick, or Pulse asks again every time | Make sure a keyring is running and unlocked: GNOME Keyring (`gnome-keyring`) or KDE Wallet. On minimal desktops, install `gnome-keyring`. |
| No sound | Choose the right device in **Settings & EQ → Library & audio → Output**, and check your system's sound settings (PipeWire / PulseAudio). |
| Apple Music won't play | Expected on Linux (protected audio isn't supported by WebKitGTK). Use Apple Music on another device, or the other sources. |
| Media keys don't work | Your desktop must support MPRIS (GNOME, KDE, Cinnamon and most others do). |

### Both

| Problem | Try this |
|---|---|
| A song won't play | The file may be damaged or in an unusual format. Try another file. |
| Spotify sign-in fails | Check that the Redirect URI is exactly `http://127.0.0.1:43821/callback`, and close any other app that uses port 43821 for Spotify sign-in. |
| A website section is blank | Check your internet connection, then click **Sign out** in that section (it clears its saved data) and sign in again. |
| My server won't connect | Check the address in a web browser first, including the port (Navidrome `4533`, Jellyfin `8096`). Use `https://` for servers on the internet. |

Still stuck? Open an issue on [GitHub](https://github.com/danny19862025/pulse-music-player/issues) with your system, Pulse version (**About**),
and what happened.

---

## 7. Building from source on Windows

Only needed if you want to change Pulse or build the installer yourself.

1. Install **[Node.js](https://nodejs.org) 22 or newer**, **[Rust](https://rustup.rs)** (stable), and **Visual Studio 2022 Build Tools**
   with the **Desktop development with C++** workload. Windows 11 already has WebView2.
2. Get the code and build:

   ```powershell
   git clone https://github.com/danny19862025/pulse-music-player.git
   ```

   ```powershell
   cd pulse-music-player
   ```

   ```powershell
   npm ci
   ```

   ```powershell
   npm run tauri build
   ```

3. The installer appears in `src-tauri\target\release\bundle\nsis\`. To run Pulse while you work on it, use `npm run tauri dev`.

If the build complains about `libcmt.lib` on a PC that also has a newer, partial Visual Studio, run the commands through
`scripts\with-vs2022.cmd`, for example `scripts\with-vs2022.cmd npm run tauri build`.

Optional: to build in a Spotify or Google client so friends don't need their own, see `src-tauri/spotify.local.example.json` and
`src-tauri/youtube.local.example.json`. Those files are git-ignored and never committed.

---

**Privacy:** Pulse has no account, no ads and no tracking. Your passwords and sign-ins stay on your computer: in Windows Credential Manager or
your Linux keyring, or inside each service's own sign-in page.
