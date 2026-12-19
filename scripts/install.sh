#!/bin/sh
set -eu

REPO="harikahono/pink"
APPID="io.github.harikahono.Pink"
BIN_DIR="$HOME/.local/bin"
SHARE_DIR="$HOME/.local/share"
UNIT_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

die() { echo "pink: $1" >&2; exit 1; }

case "$(uname -m)" in
  x86_64|amd64) ARCH="x86_64" ;;
  aarch64|arm64) ARCH="aarch64" ;;
  *) die "unsupported architecture '$(uname -m)' (supported: x86_64, aarch64)" ;;
esac

command -v curl >/dev/null 2>&1 || die "curl is required"
command -v systemctl >/dev/null 2>&1 || die "systemd user session is required (systemctl not found)"

if [ -n "${PINK_RELEASE_BASE:-}" ]; then
  BASE="$PINK_RELEASE_BASE"
else
  API="https://api.github.com/repos/$REPO/releases/latest"
  TAG="$(curl -fsSL "$API" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -1)"
  [ -n "$TAG" ] || die "cannot resolve the latest release; check your network or the repo URL"
  BASE="https://github.com/$REPO/releases/download/$TAG"
fi
echo "pink: installing ($ARCH)"

for f in "pink-$ARCH" "pink-applet-$ARCH" pink.service app.desktop app.metainfo.xml pink-256.png pink-symbolic.svg SHA256SUMS; do
  curl -fsSL "$BASE/$f" -o "$TMP/$f" || die "download failed: $f"
done

(cd "$TMP" && grep -E " (pink-$ARCH|pink-applet-$ARCH)$" SHA256SUMS | sha256sum -c -) \
  || die "checksum verification failed"

install -Dm0755 "$TMP/pink-$ARCH" "$BIN_DIR/pink"
install -Dm0755 "$TMP/pink-applet-$ARCH" "$BIN_DIR/pink-applet"
install -Dm0644 "$TMP/pink.service" "$UNIT_DIR/pink.service"
install -Dm0644 "$TMP/app.desktop" "$SHARE_DIR/applications/$APPID.desktop"
install -Dm0644 "$TMP/app.metainfo.xml" "$SHARE_DIR/metainfo/$APPID.metainfo.xml"
install -Dm0644 "$TMP/pink-256.png" "$SHARE_DIR/icons/hicolor/256x256/apps/$APPID.png"
install -Dm0644 "$TMP/pink-symbolic.svg" "$SHARE_DIR/icons/hicolor/scalable/apps/$APPID-symbolic.svg"

systemctl --user daemon-reload
systemctl --user enable --now pink

for cmd in notify-send xdg-open; do
  command -v "$cmd" >/dev/null 2>&1 || echo "pink: warning: '$cmd' not found (optional)" >&2
done

echo "pink: installed. Add the applet from COSMIC Settings > Desktop > Panel."
echo "pink: server: systemctl --user status pink"
