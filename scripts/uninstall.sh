#!/bin/sh
set -eu

APPID="io.github.harikahono.Pink"
BIN_DIR="$HOME/.local/bin"
SHARE_DIR="$HOME/.local/share"
UNIT_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"

if command -v systemctl >/dev/null 2>&1; then
  systemctl --user disable --now pink 2>/dev/null || true
fi

rm -f "$BIN_DIR/pink" "$BIN_DIR/pink-applet" \
  "$UNIT_DIR/pink.service" \
  "$SHARE_DIR/applications/$APPID.desktop" \
  "$SHARE_DIR/metainfo/$APPID.metainfo.xml" \
  "$SHARE_DIR/icons/hicolor/256x256/apps/$APPID.png" \
  "$SHARE_DIR/icons/hicolor/scalable/apps/$APPID-symbolic.svg"

if command -v systemctl >/dev/null 2>&1; then
  systemctl --user daemon-reload
fi

echo "pink: uninstalled. ~/Drops and ~/.config/pink/token were kept."
