#!/usr/bin/env bash
# Pulse Music Player: build from source and install for the current user.
#
#   git clone https://github.com/danny19862025/pulse-music-player.git
#   cd pulse-music-player
#   ./scripts/install-linux.sh
#
# What it does:
#   1. Installs the build libraries with your distribution's package manager (asks for your password once).
#      Supported: Debian, Ubuntu, Linux Mint, Pop!_OS and other Debian-based; Fedora and Nobara;
#      openSUSE; Arch, Manjaro, EndeavourOS, CachyOS and other Arch-based; Alpine; Void.
#   2. Installs Rust (rustup) and Node.js 22 (nvm) into your home folder if they're missing or too old.
#   3. Builds Pulse and installs it for you only (no root):
#        ~/.local/opt/pulse-music-player/pulse-music-player   the program
#        ~/.local/bin/pulse-music-player                      a link so it runs from a terminal
#        ~/.local/share/applications/pulse-music-player.desktop and icons   the app-menu entry
#
# Options:
#   --yes            don't ask before installing packages (for scripts)
#   --skip-deps      don't install system packages (you installed them yourself)
#   --uninstall      remove Pulse (your library, settings and sign-ins are kept)
#   --help           show this help
# Run it again any time to update (after `git pull`).
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
OPT="$HOME/.local/opt/pulse-music-player"
BIN="$HOME/.local/bin/pulse-music-player"
DESKTOP="$HOME/.local/share/applications/pulse-music-player.desktop"
ICONS="$HOME/.local/share/icons/hicolor"
NODE_MAJOR=22
RUST_MIN="1.85"

YES=0
SKIP_DEPS=0
for arg in "$@"; do
  case "$arg" in
    --yes | -y) YES=1 ;;
    --skip-deps) SKIP_DEPS=1 ;;
    --uninstall)
      rm -rf "$OPT" "$BIN" "$DESKTOP"
      for s in 32x32 128x128 256x256 512x512; do rm -f "$ICONS/$s/apps/pulse-music-player.png"; done
      echo "Removed Pulse Music Player."
      echo "Your library and settings are still in ~/.local/share/com.resonance.player and ~/.config/com.resonance.player."
      exit 0
      ;;
    --help | -h)
      sed -n '2,22p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "Unknown option: $arg (see --help)" >&2
      exit 2
      ;;
  esac
done

say() { printf '\n\033[1;35m==>\033[0m \033[1m%s\033[0m\n' "$*"; }
warn() { printf '\033[1;33mNote:\033[0m %s\n' "$*"; }
die() {
  printf '\033[1;31mError:\033[0m %s\n' "$*" >&2
  exit 1
}

# ── 1. System packages ──────────────────────────────────────────────────────────
SUDO=""
if [[ $EUID -ne 0 ]]; then
  if command -v sudo >/dev/null; then SUDO="sudo"; elif command -v doas >/dev/null; then SUDO="doas"; fi
fi

# shellcheck disable=SC1091
[[ -r /etc/os-release ]] && . /etc/os-release
IDS=" ${ID:-} ${ID_LIKE:-} "
FAMILY=""
case "$IDS" in
  *" debian "* | *" ubuntu "*) FAMILY=debian ;;
  *" fedora "* | *" rhel "*) FAMILY=fedora ;;
  *" suse "* | *" opensuse "* | *" opensuse-tumbleweed "* | *" opensuse-leap "*) FAMILY=suse ;;
  *" arch "*) FAMILY=arch ;;
  *" alpine "*) FAMILY=alpine ;;
  *" void "*) FAMILY=void ;;
esac

install_deps() {
  case "$FAMILY" in
    debian)
      $SUDO apt-get update
      $SUDO apt-get install -y git curl build-essential pkg-config file \
        libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev \
        libasound2-dev libdbus-1-dev libssl-dev libxdo-dev
      ;;
    fedora)
      $SUDO dnf install -y git curl gcc gcc-c++ make pkgconf-pkg-config file \
        webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel \
        alsa-lib-devel dbus-devel openssl-devel libxdo-devel
      ;;
    suse)
      $SUDO zypper --non-interactive install git curl file gcc gcc-c++ make pkgconf \
        webkitgtk3-devel libopenssl-devel libayatana-appindicator-devel librsvg-devel alsa-devel dbus-1-devel
      ;;
    arch)
      $SUDO pacman -Syu --noconfirm --needed git base-devel webkit2gtk-4.1 gtk3 librsvg \
        libappindicator-gtk3 alsa-lib dbus openssl xdotool curl
      ;;
    alpine)
      $SUDO apk add git curl bash build-base pkgconf file webkit2gtk-4.1-dev \
        libayatana-appindicator-dev librsvg-dev alsa-lib-dev dbus-dev openssl-dev nodejs npm
      ;;
    void)
      $SUDO xbps-install -Syu
      $SUDO xbps-install -y git curl base-devel pkg-config file libwebkit2gtk41-devel \
        libayatana-appindicator-devel librsvg-devel alsa-lib-devel dbus-devel openssl-devel
      ;;
  esac
}

if [[ $SKIP_DEPS -eq 0 ]]; then
  if [[ -z "$FAMILY" ]]; then
    warn "Your distribution (${PRETTY_NAME:-unknown}) isn't one this script knows."
    warn "Install the build libraries yourself (see LINUX.md, 'Other distributions'), then run: $0 --skip-deps"
    pkg-config --exists webkit2gtk-4.1 2>/dev/null || die "WebKitGTK 4.1 development files are missing."
  else
    say "Installing build libraries for ${PRETTY_NAME:-$FAMILY}"
    if [[ -z "$SUDO" && $EUID -ne 0 ]]; then die "Installing packages needs root, but neither sudo nor doas was found."; fi
    if [[ $YES -eq 0 && -t 0 ]]; then
      read -r -p "This uses your package manager and may ask for your password. Continue? [Y/n] " ans
      [[ "${ans:-y}" =~ ^[Yy]$ ]] || die "Stopped. Run again with --skip-deps if you install the libraries yourself."
    fi
    install_deps
  fi
fi

# ── 2. Rust and Node.js (in your home folder) ─────────────────────────────────
version_ge() { [[ "$(printf '%s\n%s\n' "$2" "$1" | sort -V | head -1)" == "$2" ]]; }

[[ -f "$HOME/.cargo/env" ]] && . "$HOME/.cargo/env"
rust_ver=$(rustc --version 2>/dev/null | awk '{print $2}' || true)
if [[ -z "$rust_ver" ]] || ! version_ge "$rust_ver" "$RUST_MIN"; then
  if command -v rustup >/dev/null; then
    say "Updating Rust (rustup)"
    rustup toolchain install stable --profile minimal && rustup default stable
  else
    say "Installing Rust (rustup) into ~/.cargo"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  fi
  . "$HOME/.cargo/env"
fi
echo "Rust: $(rustc --version)"
# rustup's Rust links fully static programs on musl systems (Alpine); the system libraries are shared ones.
# (Detected by the musl loader file: "ldd --version" exits with an error there.)
if compgen -G "/lib/ld-musl-*.so.1" >/dev/null; then export RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=-crt-static"; fi

node_major=$(node -p 'process.versions.node.split(".")[0]' 2>/dev/null || echo 0)
if [[ "$node_major" -lt $NODE_MAJOR ]]; then
  export NVM_DIR="$HOME/.nvm"
  if [[ ! -s "$NVM_DIR/nvm.sh" ]]; then
    say "Installing Node.js $NODE_MAJOR (nvm) into ~/.nvm"
    curl -fsSo- https://raw.githubusercontent.com/nvm-sh/nvm/v0.41.0/install.sh | PROFILE=/dev/null bash
  fi
  set +u # nvm does not support "set -u"
  # shellcheck disable=SC1091
  . "$NVM_DIR/nvm.sh"
  nvm install "$NODE_MAJOR" >/dev/null
  nvm use "$NODE_MAJOR" >/dev/null
  set -u
fi
echo "Node.js: $(node --version)"

# ── 3. Build and install ─────────────────────────────────────────────────────
cd "$ROOT"
say "Installing JavaScript packages"
npm ci --no-audit --no-fund
say "Building Pulse (the first build takes 5 to 15 minutes)"
npm run tauri build -- --no-bundle

say "Installing for $(id -un)"
mkdir -p "$OPT" "$(dirname "$BIN")" "$(dirname "$DESKTOP")"
install -m755 src-tauri/target/release/pulse-music-player "$OPT/pulse-music-player"
ln -sf "$OPT/pulse-music-player" "$BIN"
install -Dm644 src-tauri/icons/32x32.png "$ICONS/32x32/apps/pulse-music-player.png"
install -Dm644 src-tauri/icons/128x128.png "$ICONS/128x128/apps/pulse-music-player.png"
install -Dm644 src-tauri/icons/128x128@2x.png "$ICONS/256x256/apps/pulse-music-player.png"
install -Dm644 src-tauri/icons/icon.png "$ICONS/512x512/apps/pulse-music-player.png"
cat >"$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=Pulse Music Player
GenericName=Music Player
Comment=A customisable desktop music player
Exec=$OPT/pulse-music-player
Icon=pulse-music-player
Terminal=false
Categories=AudioVideo;Audio;Player;
Keywords=music;audio;player;jellyfin;navidrome;
StartupWMClass=pulse-music-player
EOF
update-desktop-database "$(dirname "$DESKTOP")" 2>/dev/null || true
gtk-update-icon-cache -q "$ICONS" 2>/dev/null || true

say "Done"
echo "Open \"Pulse Music Player\" from your app menu, or run: pulse-music-player"
case ":$PATH:" in
  *":$HOME/.local/bin:"*) ;;
  *) warn "~/.local/bin isn't on your PATH yet, so the 'pulse-music-player' command works after you log out and in (the app menu works now)." ;;
esac
echo "Update later with: git pull && ./scripts/install-linux.sh"
