# Install Pulse Music Player on Linux (from source)

Three commands, on any common Linux distribution. The install script installs what Pulse needs, builds it on your computer and adds
**Pulse Music Player** to your app menu.

```bash
git clone https://github.com/danny19862025/pulse-music-player.git
cd pulse-music-player
./scripts/install-linux.sh
```

The first build takes **5 to 15 minutes** (longer on slow or ARM computers). When it's done, open **Pulse Music Player** from your app menu.

> Prefer a ready-made package with no building? Download the `.deb`, `.rpm` or AppImage from the
> [latest release](https://github.com/danny19862025/pulse-music-player/releases/latest). See [INSTALL.md](INSTALL.md#4-linux).

---

## Contents

1. [Before you start: install git](#1-before-you-start-install-git)
2. [Install](#2-install)
3. [What the script does](#3-what-the-script-does)
4. [Update](#4-update)
5. [Uninstall](#5-uninstall)
6. [Options](#6-options)
7. [Other distributions (install the libraries yourself)](#7-other-distributions-install-the-libraries-yourself)
8. [Troubleshooting](#8-troubleshooting)

---

## 1. Before you start: install git

Open a **terminal** (search for *Terminal* or *Konsole* in your app menu). If `git --version` prints a version, skip to [Install](#2-install).
Otherwise install it:

| Distribution | Command |
|---|---|
| Ubuntu, Debian, Linux Mint, Pop!_OS, Zorin, elementary, KDE neon, MX, Raspberry Pi OS | `sudo apt update && sudo apt install -y git` |
| Fedora, Nobara | `sudo dnf install -y git` |
| openSUSE Tumbleweed | `sudo zypper install git` |
| Arch, Manjaro, EndeavourOS, CachyOS, Garuda | `sudo pacman -S --needed git` |
| Alpine, postmarketOS | `sudo apk add git bash` (the script needs `bash`) |
| Void Linux | `sudo xbps-install -S git bash` |

## 2. Install

Copy these lines into the terminal, one at a time:

```bash
git clone https://github.com/danny19862025/pulse-music-player.git
```

This downloads Pulse's code into a new folder called `pulse-music-player` (in your home folder if you opened a new terminal).

```bash
cd pulse-music-player
```

```bash
./scripts/install-linux.sh
```

The script shows what it's doing in purple headings:

1. **Installing build libraries.** It asks *"Continue? [Y/n]"*. Press **Enter**, then type your password when asked (nothing shows while
   you type, which is normal).
2. **Installing Rust** and **Node.js**, only if they're missing or too old. These go into your home folder, not the system.
3. **Building Pulse.** This is the long step. Lots of text scrolls past, which is normal.
4. **Installing for you,** then **Done**.

Then open **Pulse Music Player** from your app menu, or type `pulse-music-player` in a terminal. Your desktop may ask you to create or
unlock a keyring (GNOME Keyring or KDE Wallet) the first time you sign in to a service. That's where Pulse keeps your sign-ins.

**Tested automatically** on Debian 12, Ubuntu 24.04, Fedora, openSUSE Tumbleweed, Arch Linux, Alpine and Void Linux
([test runs](https://github.com/danny19862025/pulse-music-player/actions/workflows/linux-distros.yml)). Distributions based on these work
the same way: Linux Mint, Pop!_OS, Zorin, elementary, KDE neon, MX, Raspberry Pi OS, Nobara, Manjaro, EndeavourOS, CachyOS, Garuda and
postmarketOS.

## 3. What the script does

| Step | Details |
|---|---|
| **Build libraries** | Uses your package manager (`apt`, `dnf`, `zypper`, `pacman`, `apk` or `xbps`) to install WebKitGTK 4.1, GTK 3, ALSA, D-Bus, OpenSSL and the compiler tools. Needs your password (`sudo`, or `doas`). |
| **Rust** | If `rustc` is missing or older than 1.85, installs **rustup** into `~/.cargo` (or updates it). |
| **Node.js** | If `node` is missing or older than 22, installs **nvm** and Node.js 22 into `~/.nvm`. It doesn't change your shell settings. |
| **Build** | `npm ci`, then `npm run tauri build -- --no-bundle`. Everything stays inside the `pulse-music-player` folder. |
| **Install** (for your user only, no root) | The program goes in `~/.local/opt/pulse-music-player/`, the command in `~/.local/bin/pulse-music-player`, and the menu entry and icons in `~/.local/share/applications/` and `~/.local/share/icons/`. |

It never touches your music files. Your library and settings live in `~/.local/share/com.resonance.player` and
`~/.config/com.resonance.player`.

## 4. Update

From the same folder:

```bash
cd ~/pulse-music-player
git pull
./scripts/install-linux.sh
```

Updating keeps your library, playlists, settings and sign-ins. Updates build faster than the first time.

## 5. Uninstall

```bash
cd ~/pulse-music-player
./scripts/install-linux.sh --uninstall
```

This removes the program, the command and the menu entry. Your library, settings and sign-ins are kept in case you come back. To remove
those too:

```bash
rm -rf ~/.local/share/com.resonance.player ~/.config/com.resonance.player
```

Then delete the `com.resonance.player` entries in **Passwords and Keys** (Seahorse) or **KWalletManager**. Finally, you can delete the code
folder with `rm -rf ~/pulse-music-player`. The build libraries, Rust and Node.js stay installed, because other programs may use them.

## 6. Options

| Option | What it does |
|---|---|
| `--yes` | Don't ask before installing packages (for scripts and automation). |
| `--skip-deps` | Don't install system packages, because you installed the libraries yourself ([section 7](#7-other-distributions-install-the-libraries-yourself)). |
| `--uninstall` | Remove Pulse (keeps your library, settings and sign-ins). |
| `--help` | Show the built-in help. |

Example: `./scripts/install-linux.sh --yes`

## 7. Other distributions (install the libraries yourself)

If your distribution isn't one the script knows, it says so and stops. Install the equivalents of these with your package manager, then
run `./scripts/install-linux.sh --skip-deps`:

- **WebKitGTK 4.1** development files (`webkit2gtk-4.1` in `pkg-config`)
- **GTK 3**, **librsvg**, **libayatana-appindicator** (or libappindicator) development files
- **ALSA** (`alsa-lib`), **D-Bus** and **OpenSSL** development files
- a C/C++ compiler, `make`, `pkg-config`, `git`, `curl`, `file`

Check that WebKitGTK is found with `pkg-config --modversion webkit2gtk-4.1`.

The exact commands for the supported distributions are also in [INSTALL.md, section 4.10](INSTALL.md#410-build-and-install-from-source).
On **NixOS**, **Gentoo**, **SteamOS** and immutable systems such as **Fedora Silverblue / Bazzite**, the
[AppImage](INSTALL.md#45-appimage-any-distribution) is easier than building.

## 8. Troubleshooting

| Problem | Fix |
|---|---|
| `git: command not found` | Install git first ([section 1](#1-before-you-start-install-git)). |
| `Permission denied` when running the script | Run `chmod +x scripts/install-linux.sh`, or start it with `bash scripts/install-linux.sh`. |
| `destination path 'pulse-music-player' already exists` | You cloned it before. Use `cd pulse-music-player && git pull` and then run the script ([Update](#4-update)). |
| `Unable to locate package libwebkit2gtk-4.1-dev` (Debian / Ubuntu) | Your release is too old. You need Ubuntu 22.04 or Debian 12 or newer. |
| The build stops with "killed" or runs out of memory | The final step needs about 3 GB of RAM. Close other apps, or add swap, then run the script again. It continues where it stopped. |
| `pulse-music-player: command not found` straight after installing | Log out and back in so `~/.local/bin` is on your PATH. The app menu entry works straight away. |
| The window is blank, black or flickers (often NVIDIA) | Start it with `WEBKIT_DISABLE_DMABUF_RENDERER=1 pulse-music-player`. If that helps, add the same variable to the `Exec=` line in `~/.local/share/applications/pulse-music-player.desktop`. |
| Sign-ins aren't remembered | A keyring must be running and unlocked. See [INSTALL.md, section 4.9](INSTALL.md#49-keyring-and-desktop-notes) for your desktop. |
| Something else | Run the script again and copy the last 30 lines it prints into a [GitHub issue](https://github.com/danny19862025/pulse-music-player/issues), with your distribution and version. |
