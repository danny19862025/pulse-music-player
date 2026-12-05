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
4. [Linux](#4-linux) (build from source in three commands: [LINUX.md](LINUX.md)): [find your distribution](#41-find-your-distribution), [Debian / Ubuntu / Mint (.deb)](#42-debian-family-deb),
   [Fedora / openSUSE (.rpm)](#43-fedora-and-opensuse-rpm), [Fedora Atomic](#44-fedora-atomic-silverblue-kinoite-bazzite-aurora-bluefin),
   [AppImage](#45-appimage-any-distribution), [Arch](#46-arch-linux-and-arch-based), [SteamOS](#47-steamos-steam-deck), [NixOS](#48-nixos),
   [keyring and desktops](#49-keyring-and-desktop-notes), [build from source](#410-build-and-install-from-source),
   [differences](#411-whats-different-on-linux), [data and uninstalling](#412-where-your-data-lives-and-removing-everything)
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
| **Ubuntu, Debian, Linux Mint, Pop!_OS, Zorin, elementary, KDE neon, MX, ChromeOS** | `_amd64.deb` | about 8 MB |
| **Fedora, Nobara, openSUSE Tumbleweed** | `.x86_64.rpm` | about 8 MB |
| **Any other Linux** (Arch, Manjaro, SteamOS, NixOS, Void, Gentoo, Leap…) or if you're unsure | `_amd64.AppImage` | about 80 MB |

Not sure which Linux you have? See the [distribution table](#41-find-your-distribution).

GitHub shows spaces in file names as dots, for example `Pulse.Music.Player_0.2.0_x64-setup.exe`. That's normal.

## 2. What your computer needs

| | Windows | Linux |
|---|---|---|
| **System** | Windows 10 (version 1809 or newer) or Windows 11, 64-bit | 64-bit (x86_64) with glibc 2.35+ and a desktop such as GNOME, KDE Plasma, Cinnamon, Xfce or a Wayland compositor. Ubuntu 22.04 / Debian 12 / Fedora 39 / Mint 21 or newer ([full list](#41-find-your-distribution)) |
| **Web engine** | Microsoft **WebView2** (built into Windows 11; the installer adds it on Windows 10 if missing) | **WebKitGTK 4.1** (installed automatically by the `.deb` and `.rpm`; included in the AppImage) |
| **Sound** | Any speakers, headphones or USB DAC | PipeWire, PulseAudio or ALSA |
| **Sign-ins** | Windows Credential Manager (built in) | A system keyring: GNOME Keyring or KDE Wallet |
| **Disk space** | About 20 MB, plus your library's cover cache | About 20 MB (AppImage: about 80 MB) |
| **Admin rights** | Not needed | Needed for `.deb` / `.rpm` only (not for the AppImage or a source install) |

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

Pulse runs on **64-bit (x86_64) Linux** with **glibc 2.35 or newer** and **WebKitGTK 4.1**. That covers every current mainstream
distribution from 2022 onwards. Find yours in the table, then follow the linked steps.

### 4.1 Find your distribution

| Distribution | Use | Steps |
|---|---|---|
| **Ubuntu** 22.04 / 24.04 / newer, and Kubuntu, Xubuntu, Lubuntu, Ubuntu MATE, Ubuntu Budgie | `.deb` | [4.2](#42-debian-family-deb) |
| **Linux Mint** 21 / 22, **LMDE** 6 | `.deb` | [4.2](#42-debian-family-deb) |
| **Debian** 12 (bookworm) / 13 (trixie) | `.deb` | [4.2](#42-debian-family-deb) |
| **Pop!_OS** 22.04 / 24.04, **Zorin OS** 17, **elementary OS** 7 / 8, **KDE neon**, **MX Linux** 23, **Kali**, **Deepin** 23, **Peppermint**, **Bodhi** 7 | `.deb` | [4.2](#42-debian-family-deb) |
| **ChromeOS** (Linux development environment) | `.deb` | [4.2](#42-debian-family-deb) |
| **Fedora** Workstation / KDE / spins 39 or newer, **Nobara**, **Ultramarine** | `.rpm` | [4.3](#43-fedora-and-opensuse-rpm) |
| **openSUSE Tumbleweed**, **Slowroll** | `.rpm` | [4.3](#43-fedora-and-opensuse-rpm) |
| **openSUSE Leap** 15.6 / 16 | AppImage | [4.5](#45-appimage-any-distribution) |
| **Fedora Silverblue, Kinoite, Bazzite, Aurora, Bluefin** (atomic) | `.rpm` via `rpm-ostree`, or AppImage | [4.4](#44-fedora-atomic-silverblue-kinoite-bazzite-aurora-bluefin) |
| **Arch Linux**, **Manjaro**, **EndeavourOS**, **Garuda**, **CachyOS**, **ArcoLinux** | AppImage, or build | [4.6](#46-arch-linux-and-arch-based) |
| **SteamOS** (Steam Deck, Desktop Mode) | AppImage | [4.7](#47-steamos-steam-deck) |
| **NixOS** | AppImage with `appimage-run` | [4.8](#48-nixos) |
| **Void Linux** (glibc) | AppImage, or build | [4.5](#45-appimage-any-distribution) / [4.10](#410-build-and-install-from-source) |
| **Gentoo**, **Solus**, **Mageia** 9, **PCLinuxOS**, **Clear Linux**, **AlmaLinux / Rocky / RHEL 10** | AppImage | [4.5](#45-appimage-any-distribution) |
| **Alpine**, **postmarketOS** (musl) | Build from source (the AppImage needs glibc) | [4.10](#410-build-and-install-from-source) |
| **Raspberry Pi OS** 64-bit and other ARM (aarch64) | Build from source (no ARM packages yet) | [4.10](#410-build-and-install-from-source) |

**Too old for Pulse:** Ubuntu 20.04 and older, Debian 11 and older, Linux Mint 20 and older, RHEL / Alma / Rocky / CentOS 9 and older, and
Slackware 15. They lack WebKitGTK 4.1 or have an older glibc. Upgrade to a current release.

### 4.2 Debian family (.deb)

For Ubuntu, Debian, Linux Mint, Pop!_OS, Zorin, elementary, KDE neon, MX, Kali, Deepin, ChromeOS and the other `.deb` systems in the table.

1. Download [`Pulse.Music.Player_0.2.0_amd64.deb`](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/Pulse.Music.Player_0.2.0_amd64.deb)
   (or the newest `_amd64.deb` from the [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest)).
2. Install it, either with the mouse or with the terminal.

**With the mouse,** depending on your system:

| System | How |
|---|---|
| Linux Mint, LMDE, MX | Double-click the file. **Package Installer** opens. Click **Install Package**. |
| Ubuntu 24.04 and newer | Right-click the file and choose **Open With → App Center**, then **Install**. If App Center won't open it, use the terminal (below). |
| Ubuntu 22.04, Zorin | Double-click the file. **Software** opens. Click **Install**. |
| Pop!_OS 22.04, elementary OS | Double-click the file. **Eddy** opens. Click **Install**. Other versions: use the terminal. |
| KDE neon, Kubuntu | Double-click the file. **Discover** opens. Click **Install**. |
| ChromeOS | Move the file into **Linux files** in the Files app, right-click it, then choose **Install with Linux**. |
| Debian (GNOME / KDE) | Use the terminal: Debian doesn't open local `.deb` files in its software centre. |

**With the terminal** (works on all of them, and shows clearly if anything is missing):

```bash
cd ~/Downloads
sudo apt update
sudo apt install ./Pulse.Music.Player_0.2.0_amd64.deb
```

`apt` also installs what Pulse needs (WebKitGTK 4.1, GTK 3, ALSA). On a minimal Debian without `sudo`, run the same commands as root with `su -`.

Start **Pulse Music Player** from your app menu, or run `pulse-music-player`.

- **Update:** install the newer `.deb` the same way. Your library, settings and sign-ins are kept.
- **Uninstall:** `sudo apt remove pulse-music-player`

### 4.3 Fedora and openSUSE (.rpm)

1. Download [`Pulse.Music.Player-0.2.0-1.x86_64.rpm`](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/Pulse.Music.Player-0.2.0-1.x86_64.rpm)
   (or the newest `.x86_64.rpm` from the [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest)).
2. Install it.

**Fedora, Nobara, Ultramarine.** Double-click the file and **Software** (KDE: **Discover**) offers **Install**. Or use the terminal:

```bash
cd ~/Downloads
sudo dnf install ./Pulse.Music.Player-0.2.0-1.x86_64.rpm
```

**openSUSE Tumbleweed / Slowroll.** The package isn't signed, so tell `zypper` that's expected:

```bash
cd ~/Downloads
sudo zypper install --allow-unsigned-rpm ./Pulse.Music.Player-0.2.0-1.x86_64.rpm
```

Start **Pulse Music Player** from your app menu, or run `pulse-music-player`.

- **Update:** install the newer `.rpm` the same way.
- **Uninstall:** `sudo dnf remove pulse-music-player` (openSUSE: `sudo zypper remove pulse-music-player`)

### 4.4 Fedora Atomic (Silverblue, Kinoite, Bazzite, Aurora, Bluefin)

These systems can't install a package directly. Choose one option:

- **Layer the `.rpm`** (adds Pulse to the system; needs a restart):

  ```bash
  rpm-ostree install ~/Downloads/Pulse.Music.Player-0.2.0-1.x86_64.rpm
  systemctl reboot
  ```

  To update, first remove the old one with `rpm-ostree uninstall pulse-music-player`, then layer the new file. To remove it, run the same
  `uninstall` command and restart.
- **Or use the AppImage** with **Gear Lever** (from Flathub). Nothing is layered, and Gear Lever adds the
  app-menu entry and handles updates. See [4.5](#45-appimage-any-distribution).

### 4.5 AppImage (any distribution)

An AppImage is a single file containing Pulse and the libraries it needs. Nothing is installed, and no password is needed. It needs a
glibc-based distribution (not Alpine) from 2022 or newer.

1. Download [`Pulse.Music.Player_0.2.0_amd64.AppImage`](https://github.com/danny19862025/pulse-music-player/releases/download/v0.2.0/Pulse.Music.Player_0.2.0_amd64.AppImage)
   (82 MB).
2. Move it somewhere permanent, for example a new folder `~/Applications`.
3. Make it runnable. Right-click it, choose **Properties → Permissions**, and tick **Allow executing file as program** (KDE: **Is executable**).
   Or:

   ```bash
   mkdir -p ~/Applications && mv ~/Downloads/Pulse.Music.Player_0.2.0_amd64.AppImage ~/Applications/
   chmod +x ~/Applications/Pulse.Music.Player_0.2.0_amd64.AppImage
   ```

4. Double-click it, or run `~/Applications/Pulse.Music.Player_0.2.0_amd64.AppImage`.

**If it doesn't start** and a terminal shows `libfuse.so.2` or "AppImages require FUSE", install FUSE 2 for your system:

| System | Command |
|---|---|
| Ubuntu 22.04, Debian 12, Mint 21 | `sudo apt install libfuse2` |
| Ubuntu 24.04 and newer, Mint 22, Debian 13 | `sudo apt install libfuse2t64` |
| Fedora | `sudo dnf install fuse-libs` |
| openSUSE | `sudo zypper install libfuse2` |
| Arch, Manjaro, EndeavourOS, CachyOS | `sudo pacman -S fuse2` |
| Void | `sudo xbps-install -S fuse` |
| Gentoo | `sudo emerge --ask sys-fs/fuse:0` |

Or run it without FUSE: `./Pulse.Music.Player_0.2.0_amd64.AppImage --appimage-extract-and-run`.

**Add it to your app menu:** install **Gear Lever** (Flathub) or **AppImageLauncher**, then open the AppImage with it once. Or create
`~/.local/share/applications/pulse-music-player.desktop` yourself:

```ini
[Desktop Entry]
Type=Application
Name=Pulse Music Player
Exec=/home/YOUR-NAME/Applications/Pulse.Music.Player_0.2.0_amd64.AppImage
Icon=multimedia-player
Categories=AudioVideo;Audio;Player;
```

- **Update:** download the newer AppImage, make it runnable, and delete the old one. (Gear Lever can do this for you.)
- **Uninstall:** delete the file, and the `.desktop` file if you made one.

### 4.6 Arch Linux and Arch-based

For Arch, Manjaro, EndeavourOS, Garuda, CachyOS and ArcoLinux.

- **Quickest:** the AppImage ([4.5](#45-appimage-any-distribution)). Install `fuse2` first if it isn't there.
- **Native build** (adds Pulse to your menu and runs it without FUSE). Install git with `sudo pacman -S --needed git`, then:

  ```bash
  git clone https://github.com/danny19862025/pulse-music-player.git
  cd pulse-music-player
  ./scripts/install-linux.sh
  ```

  The script installs the build packages with `pacman`, plus Rust and Node.js if needed. Full guide: [LINUX.md](LINUX.md).
  Update with `git pull && ./scripts/install-linux.sh`. Remove with `./scripts/install-linux.sh --uninstall`.

### 4.7 SteamOS (Steam Deck)

1. Switch to **Desktop Mode** (Steam button → **Power → Switch to Desktop**).
2. Open **Discover**, install **Gear Lever**, and download the AppImage with the browser.
3. Open the AppImage with Gear Lever and follow its prompt to add it to your app menu.
4. Optional: in Steam, choose **Add a Non-Steam Game** and pick **Pulse Music Player** so it shows up in Gaming Mode. Pulse works best in
   Desktop Mode, with a keyboard and mouse.

SteamOS updates don't affect it, because nothing is installed into the system.

### 4.8 NixOS

NixOS can't run normal AppImages directly. Use `appimage-run`:

```bash
nix-shell -p appimage-run --run "appimage-run ~/Downloads/Pulse.Music.Player_0.2.0_amd64.AppImage"
```

To keep it permanently, add `appimage-run` to `environment.systemPackages`, or enable `programs.appimage.enable = true;` with
`programs.appimage.binfmt = true;` in your configuration so AppImages start with a double-click. Your desktop needs a Secret Service
keyring for sign-ins: enable `services.gnome.gnome-keyring.enable = true;` if you don't use GNOME or KDE.

### 4.9 Keyring and desktop notes

Pulse keeps sign-ins (Spotify, YouTube, My server) in your desktop's keyring through the standard **Secret Service**:

| Desktop | What to know |
|---|---|
| **GNOME**, Ubuntu, Pop!_OS, Zorin, Fedora Workstation | GNOME Keyring is built in. Nothing to do. |
| **KDE Plasma** (Kubuntu, KDE neon, Fedora KDE, Manjaro KDE, Bazzite, SteamOS) | KDE Wallet. The first time, it asks you to create or unlock a wallet. Choose a password, or a blank one if you don't want to be asked again. |
| **Cinnamon, MATE, Xfce, Budgie** | They usually ship GNOME Keyring. If sign-ins don't stick, install `gnome-keyring`. |
| **Tiling window managers** (Sway, Hyprland, i3, river) | Install `gnome-keyring` and start it in your session, for example `exec gnome-keyring-daemon --start --components=secrets`. **KeePassXC** with Secret Service integration also works. |

Pulse works on both **Wayland** and **X11**. Media keys and your desktop's media controls work through **MPRIS** (the GNOME / KDE media
widget, `playerctl` and similar).

### 4.10 Build and install from source

**The easy way: three commands.** The step-by-step guide is in [LINUX.md](LINUX.md). After installing `git`, run:

```bash
git clone https://github.com/danny19862025/pulse-music-player.git
cd pulse-music-player
./scripts/install-linux.sh
```

On Debian, Ubuntu, Fedora, openSUSE, Arch, Alpine and Void (and their derivatives), the script installs the build libraries with your
package manager, installs Rust and Node.js 22 into your home folder if needed, builds Pulse, and adds it to your app menu for your user
only (no root). This whole process is
[tested automatically on each of those distributions](https://github.com/danny19862025/pulse-music-player/actions/workflows/linux-distros.yml).

**Doing it by hand** (or on another distribution, then run the script with `--skip-deps`):

**1. Install the build libraries.** These exact commands are tested automatically on each listed system
([Linux distributions workflow](https://github.com/danny19862025/pulse-music-player/actions/workflows/linux-distros.yml)):

```bash
# Debian 12+, Ubuntu 22.04+, Linux Mint, Pop!_OS, Zorin, elementary, Raspberry Pi OS (64-bit)
sudo apt update
sudo apt install -y git curl build-essential pkg-config file \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev \
  libasound2-dev libdbus-1-dev libssl-dev libxdo-dev

# Fedora, Nobara
sudo dnf install -y git curl gcc gcc-c++ make pkgconf-pkg-config file \
  webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel \
  alsa-lib-devel dbus-devel openssl-devel libxdo-devel

# openSUSE Tumbleweed
sudo zypper install git curl file gcc gcc-c++ make pkgconf \
  webkitgtk3-devel libopenssl-devel libayatana-appindicator-devel librsvg-devel alsa-devel dbus-1-devel

# Arch, Manjaro, EndeavourOS, CachyOS
sudo pacman -Syu --needed git base-devel webkit2gtk-4.1 gtk3 librsvg \
  libappindicator-gtk3 alsa-lib dbus openssl xdotool curl

# Alpine, postmarketOS
sudo apk add git curl bash build-base pkgconf file webkit2gtk-4.1-dev \
  libayatana-appindicator-dev librsvg-dev alsa-lib-dev dbus-dev openssl-dev

# Void Linux
sudo xbps-install -Syu
sudo xbps-install -y git curl base-devel pkg-config file libwebkit2gtk41-devel \
  libayatana-appindicator-devel librsvg-devel alsa-lib-devel dbus-devel openssl-devel
```

**2. Install Rust** (any distribution):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

On **Alpine / postmarketOS** (musl), also run `export RUSTFLAGS="-C target-feature=-crt-static"` before building, so Rust links
against the system's shared libraries. (The install script does this for you.)

**3. Install Node.js 22 or newer.** Check with `node --version`. Fedora, Arch, Alpine, Void and openSUSE Tumbleweed have a new enough
version (`nodejs` and `npm` packages). Debian and Ubuntu ship an older one, so use **nvm**:

```bash
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.41.0/install.sh | bash
source ~/.nvm/nvm.sh
nvm install 22
```

**4. Get the code and install:**

```bash
git clone https://github.com/danny19862025/pulse-music-player.git
cd pulse-music-player
scripts/install-linux.sh
```

The first build takes 5 to 15 minutes (longer on a Raspberry Pi). Afterwards, **Pulse Music Player** is in your app menu and the
`pulse-music-player` command works (it's in `~/.local/bin`).

- **Update:** `git pull`, then `scripts/install-linux.sh` again.
- **Uninstall:** `scripts/install-linux.sh --uninstall`. Your library and settings are kept.
- **Packages instead:** `npm ci` and then `npm run tauri build` create `.deb`, `.rpm` and AppImage files in `src-tauri/target/release/bundle/`.

### 4.11 What's different on Linux

- **Bit-perfect (exclusive) output** is Windows-only for now. Normal output works with **PipeWire**, **PulseAudio** and **ALSA**, with the
  equalizer, volume levelling and crossfade.
- **Apple Music** may not play inside Pulse, because Linux's web engine can't play Apple's protected audio. Browsing and signing in still work.
- **Taskbar thumbnail buttons** are a Windows feature. Use the player bar, the mini player (**Ctrl + M**), media keys or your desktop's media
  widget.

### 4.12 Where your data lives, and removing everything

| What | Where |
|---|---|
| Library database, cover cache and website sign-ins | `~/.local/share/com.resonance.player/` |
| Settings and your last queue | `~/.config/com.resonance.player/` (**About → Open settings folder** opens it) |
| Passwords and tokens (Spotify, YouTube, My server) | Your keyring: search for `com.resonance.player` in **Passwords and Keys** (Seahorse) or **KWalletManager** |

| Installed with | Uninstall |
|---|---|
| `.deb` | `sudo apt remove pulse-music-player` |
| `.rpm` | `sudo dnf remove pulse-music-player` / `sudo zypper remove pulse-music-player` |
| `rpm-ostree` | `rpm-ostree uninstall pulse-music-player`, then restart |
| AppImage | Delete the file (and your `.desktop` file, if you made one) |
| From source | `scripts/install-linux.sh --uninstall` |

Uninstalling keeps your library, settings and sign-ins. To remove those too, delete both folders above and the keyring entries. Your music
files are never touched.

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
| `.deb` / `.rpm` says dependencies are missing | Install with the terminal command in [4.2](#42-debian-family-deb) or [4.3](#43-fedora-and-opensuse-rpm); `apt`, `dnf` and `zypper` fetch them. Your system needs WebKitGTK **4.1** (see the [distribution table](#41-find-your-distribution)). |
| AppImage doesn't open | Make it executable and install FUSE 2 ([4.5](#45-appimage-any-distribution)), or run it with `--appimage-extract-and-run`. On NixOS use `appimage-run` ([4.8](#48-nixos)). |
| Window is blank, black or flickers (often NVIDIA) | Start it with `WEBKIT_DISABLE_DMABUF_RENDERER=1 pulse-music-player` (AppImage: put the same variable before the AppImage path). If that helps, add it to the app-menu entry's command. |
| Sign-in doesn't stick, or Pulse asks again every time | A keyring must be running and unlocked; see [4.9](#49-keyring-and-desktop-notes) for your desktop. |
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
