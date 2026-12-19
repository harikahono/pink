<div align="center">
  <img src="assets/pink-512.png" width="120" alt="Pink logo">

  # Pink
  *Drop files between your Android phone and your Pop!_OS laptop, straight over the local network.*

  [Features](#features) • [Installation](#installation) • [Usage](#usage) • [Configuration](#configuration) • [Development](#development)
</div>

Pink is a tiny, self-contained file drop for one phone and one laptop on the same WiFi
or phone hotspot. A single Rust binary serves an upload page on your LAN, and a COSMIC
panel applet shows a QR code so the phone can open it in one scan. No account, no cloud,
no internet round-trip — files land as plain files in `~/Drops/YYYY-MM-DD/`.

## How it works

```text
Phone (Chrome)            Laptop: pink.service (systemd user)        pink server :7465
    |                             |                                       |
    | scan QR in applet popup --->| reads token + LAN IP, probes server   |
    |  GET /?t=<token>            |                                       | sets HttpOnly cookie
    |  POST /upload (batch)       |                                       | -> ~/Drops/YYYY-MM-DD/
    |  GET /api/files, /f/...     |                                       | + notify-send
    |                             |  [Buka di browser] -> xdg-open        |
```

- A **systemd user service** owns the server: it starts at login, restarts on crash
  (`Restart=on-failure`), and keeps port `7465`. The COSMIC panel applet is an observer:
  it reads the token, computes the LAN address from the default route, shows the QR
  (`http://<ip>:7465/?t=<token>`), and probes `http://127.0.0.1:7465/` for its status
  icon. Removing the applet does **not** stop the server.
- Every data route requires the session cookie obtained by scanning the QR. Uploads are
  sanitized (`dirname` stripped, control chars dropped), deduplicated as `name (1).ext`,
  written atomically, and capped at 50 MB per request.
- Arrivals trigger one desktop notification per batch; clicking it opens that day's folder.

## Features

- **Phone → laptop**: pick or drag files, they land in `~/Drops/<date>/` with a thumbnail list.
- **Laptop → phone**: the same page lists everything; tap an item to download it.
- **COSMIC panel applet**: QR popup, server status icon with error state, two actions —
  open the web UI in the XDG default browser or open `~/Drops`.
- **No configuration**: fixed port `7465`, folder `~/Drops`, one token file at
  `~/.config/pink/token` (mode `0600`).
- **Follows your device**: UI copy in Indonesian or English from the browser locale, light
  or dark from `prefers-color-scheme`, accent `#FE2A85`.
- **Private by default on the LAN**: token + cookie on all data routes, filename
  sanitization, 50 MB limit, no directory listing outside `~/Drops`.

> [!NOTE]
> The phone flow is a plain browser shortcut (`Add to Home screen`), not an installable
> PWA. Web Share Target requires HTTPS, so "Share → Pink" from the Android share sheet is
> intentionally out of scope for this version.

## Requirements

- Any Linux desktop with a systemd user session — the server runs anywhere; the panel
  applet is COSMIC-only.
- Phone and laptop on the same network: home WiFi, or the laptop connected to the phone's
  hotspot.
- No Rust toolchain needed for the prebuilt install. Building from source needs Rust via
  [rustup](https://rustup.rs) (`rustc` 1.93+) and the libcosmic build dependencies:
  ```bash
  sudo apt install libwayland-dev libxkbcommon-dev pkg-config cmake \
    libfontconfig-dev libfreetype-dev libexpat1-dev just libnotify-bin potrace
  ```

## Installation

Install the latest release (binaries, systemd user service, applet files):

```bash
curl -fsSL https://raw.githubusercontent.com/harikahono/pink/main/scripts/install.sh | sh
```

This installs under `~/.local` and enables the user service:

```text
~/.local/bin/pink
~/.local/bin/pink-applet
~/.config/systemd/user/pink.service        (enabled, running)
~/.local/share/applications/io.github.harikahono.Pink.desktop
~/.local/share/metainfo/io.github.harikahono.Pink.metainfo.xml
~/.local/share/icons/hicolor/256x256/apps/io.github.harikahono.Pink.png
~/.local/share/icons/hicolor/scalable/apps/io.github.harikahono.Pink-symbolic.svg
```

From source (developers): `just install` builds both binaries in release mode and
performs the same install steps, including enabling the service.

Then add the applet: **COSMIC Settings → Desktop → Panel → Configure panel applets → Add
applet → Pink**. Removing the applet does not stop the server.

To remove everything (keeps `~/Drops` and your token):

```bash
curl -fsSL https://raw.githubusercontent.com/harikahono/pink/main/scripts/uninstall.sh | sh
# or, from source: just uninstall
```

## Troubleshooting

```bash
systemctl --user status pink         # is the server running?
journalctl --user -u pink -n 50      # recent logs (port conflicts show here)
systemctl --user restart pink        # pick up a new binary or clear a stuck state
systemctl --user stop pink           # stop the server (removal is on next login)
```

## Usage

### First time

1. Click the Pink icon in the panel; the popup shows a QR code.
2. On Android, scan it with the camera app → Chrome opens `http://<ip>:7465/?t=<token>`
   (the token sets the login cookie and redirects to the page).
3. Chrome menu → **Add to Home screen** → a Pink shortcut appears. Use that shortcut from
   then on; you only rescan if the laptop's IP changes.

### Phone → laptop

1. Take a screenshot, open the Pink shortcut, tap **Pilih file / Choose files** (or drag on
   desktop), select one or more files, and send.
2. Files are saved to `~/Drops/YYYY-MM-DD/`; the laptop shows one **Pink** notification per
   batch. Clicking it opens that day's folder.

### Laptop → phone

1. Press **Open in browser** in the applet popup (or open the URL once).
2. Upload files from the laptop as usual.
3. On the phone, open the Pink shortcut and tap the file to download it. Chrome saves it
   to `Download/` on internal storage.

> [!TIP]
> Browser downloads on Android always need a tap; only the laptop side auto-saves. That is
> a browser restriction, not a server limitation.

## Configuration

Everything is fixed by design; change the constants and rebuild if you need different values.

| Setting | Value | Where |
|---|---|---|
| Port | `7465` | `pink/src/lib.rs` |
| Drops folder | `~/Drops/<YYYY-MM-DD>/` | `pink/src/main.rs` (`drops_dir`) |
| Token | 256-bit hex in `~/.config/pink/token` | `pink/src/auth.rs` |
| Max upload | 50 MB per request | `pink/src/lib.rs` (`MAX_UPLOAD_BYTES`) |
| App ID | `io.github.harikahono.Pink` | `pink-applet/src/main.rs`, `justfile` |
| Accent color | `#FE2A85` | `pink/src/web/index.html` |

Collision handling appends ` (1)`, ` (2)`, … before the extension. Empty or traversal-like
names are rejected. Dotfiles are never listed or served.

## Development

```bash
cargo test --workspace          # auth, storage, routes, notifications, applet
cargo run -p pink               # server only, prints "Pink listening on port 7465"
cargo run -p pink-applet        # applet (needs COSMIC panel env; use just install instead)
```

To run the applet while developing against `cargo run -p pink`, stop the service first
(`systemctl --user stop pink`) so port `7465` is free.

Repository layout:

```text
pink/               axum server + embedded single-page UI (pink/src/web/index.html)
pink-applet/        libcosmic panel applet (software-rendered, no wgpu) + systemd unit
assets/             logo source, raster icons, favicon, traced symbolic SVG
openspec/           specs and changes (proposal, design, tasks)
scripts/            install.sh / uninstall.sh (release install without Rust)
justfile            build / run / install / uninstall (source build)
```

The first build pulls the libcosmic dependency tree (~500 MB into `~/.cargo`) and takes a
few minutes; `cargo clean` afterwards frees several GB of `target/`. Specs live in
`openspec/specs/` (`transfer-api`, `panel-applet`, plus the added capabilities in the
latest change).

> [!WARNING]
> `pink` binds `0.0.0.0:7465` over plain HTTP. That is fine on a home WiFi or personal
> hotspot; avoid untrusted networks, since the token and files travel unencrypted on the
> LAN.
