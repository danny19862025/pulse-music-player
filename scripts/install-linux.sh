#!/usr/bin/env bash
# Builds Pulse Music Player and installs it for the current user (no root needed):
#   ~/.local/opt/pulse-music-player/pulse-music-player   the program
#   ~/.local/bin/pulse-music-player                      a link so it runs from a terminal
#   ~/.local/share/applications/pulse-music-player.desktop and icons   the app-menu entry
# Run again to update. Use --uninstall to remove it (your library and settings are kept).
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
OPT="$HOME/.local/opt/pulse-music-player"
BIN="$HOME/.local/bin/pulse-music-player"
DESKTOP="$HOME/.local/share/applications/pulse-music-player.desktop"
ICONS="$HOME/.local/share/icons/hicolor"

if [[ "${1:-}" == "--uninstall" ]]; then
  rm -rf "$OPT" "$BIN" "$DESKTOP"
  for s in 32x32 128x128 256x256 512x512; do rm -f "$ICONS/$s/apps/pulse-music-player.png"; done
  echo "Removed Pulse Music Player. Your library and settings are still in ~/.local/share/com.resonance.player and ~/.config/com.resonance.player."
  exit 0
fi

cd "$ROOT"
[[ -d node_modules ]] || npm ci
npm run tauri build -- --no-bundle

mkdir -p "$OPT" "$(dirname "$BIN")" "$(dirname "$DESKTOP")"
install -m755 src-tauri/target/release/pulse-music-player "$OPT/pulse-music-player"
ln -sf "$OPT/pulse-music-player" "$BIN"
install -Dm644 src-tauri/icons/32x32.png "$ICONS/32x32/apps/pulse-music-player.png"
install -Dm644 src-tauri/icons/128x128.png "$ICONS/128x128/apps/pulse-music-player.png"
install -Dm644 src-tauri/icons/128x128@2x.png "$ICONS/256x256/apps/pulse-music-player.png"
install -Dm644 src-tauri/icons/icon.png "$ICONS/512x512/apps/pulse-music-player.png"
cat > "$DESKTOP" <<EOF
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
echo "Installed. Open \"Pulse Music Player\" from your app menu, or run: pulse-music-player"
