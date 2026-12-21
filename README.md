<div align="center">
  <img src="assets/pink-512.png" width="120" alt="Pink logo">

  # Pink
  *Drop files between your Android phone and your laptop, straight over the local network.*

  [Features](#features) • [Installation](#installation) • [Usage](#usage) • [Configuration](#configuration) • [Development](#development)
</div>

Pink is a tiny, self-contained file drop for one phone and one laptop on the same WiFi
or phone hotspot. A single Rust binary serves an upload page on your LAN, and a COSMIC
panel applet shows a QR code so the phone can open it in one scan. No account, no cloud,
no internet round-trip — files land as plain files in `~/Drops/YYYY-MM-DD/`.

## How it works

![How Pink works](docs/how-it-works.png)

- The server runs in the background: on Linux a **systemd user service**, on Windows a
  **Task Scheduler logon task** (restarted by a 1-minute watchdog trigger). It starts at
  login, keeps port `7465`. On Linux the COSMIC panel applet is an observer: it reads the
  token, computes the LAN address from the default route, shows the QR
  (`http://<ip>:7465/?t=<token>`), and probes `http://127.0.0.1:7465/` for its status
  icon. Removing the applet does **not** stop the server. On any desktop, `pink open`
  opens a loopback-only QR page in the default browser (the Windows Start Menu shortcut
  runs it for you).
- Every data route requires the session cookie obtained by scanning the QR. Uploads are
  sanitized (`dirname` stripped, control chars dropped), deduplicated as `name (1).ext`,
  written atomically, and capped at 50 MB per request.
- Arrivals trigger one desktop notification per batch; clicking it opens that day's folder.

## Features

- **Phone → laptop**: pick or drag files, they land in `~/Drops/<date>/` with a thumbnail list.
- **Laptop → phone**: the same page lists everything; tap an item to download it, tap
  **×** on a row to delete that copy from `~/Drops`, or tick files (select-all per day
  included) for a confirmed bulk delete — plus a global delete-all. Your original file,
  wherever it lives, is untouched.
- **COSMIC panel applet** (Linux): QR popup, server status icon with error state, two
  actions — open the web UI in the XDG default browser or open `~/Drops`.
- **QR page without COSMIC**: `pink open` (or the Windows Start Menu shortcut) opens a
  loopback-only QR page in the default browser.
- **No configuration**: fixed port `7465`, folder `~/Drops`, one token file per OS
  (`~/.config/pink/token` on Linux, `%APPDATA%\pink\token` on Windows).
- **Follows your device**: UI copy in Indonesian or English from the browser locale, light
  or dark from `prefers-color-scheme`, accent `#FE2A85`.
- **Private by default on the LAN**: token + cookie on all data routes, filename
  sanitization, 50 MB limit, no directory listing outside `~/Drops`.

> [!NOTE]
> The phone flow is a plain browser shortcut (`Add to Home screen`), not an installable
> PWA. Web Share Target requires HTTPS, so "Share → Pink" from the Android share sheet is
> intentionally out of scope for this version.

## Requirements

- **Linux**: any desktop with a systemd user session — the server runs anywhere; the
  panel applet is COSMIC-only.
- **Windows 10/11 x64**: PowerShell 5.1 (built in). The server runs as a per-user
  Task Scheduler logon task in your interactive session (needed for toasts).
- **macOS**: not supported yet (planned).
- Phone and laptop on the same network: home WiFi, or the laptop connected to the phone's
  hotspot.
- No Rust toolchain needed for the prebuilt install. Building from source needs Rust via
  [rustup](https://rustup.rs) (`rustc` 1.93+); on Linux also the libcosmic build
  dependencies:
  ```bash
  sudo apt install libwayland-dev libxkbcommon-dev pkg-config cmake \
    libfontconfig-dev libfreetype-dev libexpat1-dev just libnotify-bin potrace
  ```

## Installation

### Linux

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

### Windows

Run in PowerShell (no admin needed):

```powershell
irm https://raw.githubusercontent.com/harikahono/pink/main/scripts/install.ps1 | iex
```

This installs `%LOCALAPPDATA%\Programs\Pink\pink.exe`, adds it to your user PATH,
creates a **Pink** Start Menu shortcut that opens the QR page, registers the
`io.github.harikahono.Pink` AUMID for toasts, and registers/starts the `Pink` logon
scheduled task. The first bind may trigger a Windows Firewall prompt — allow it on
**Private** networks.

Uninstall (keeps `~/Drops` and `%APPDATA%\pink\token`):

```powershell
irm https://raw.githubusercontent.com/harikahono/pink/main/scripts/uninstall.ps1 | iex
```

## Troubleshooting

Linux:

```bash
systemctl --user status pink         # is the server running?
journalctl --user -u pink -n 50      # recent logs (port conflicts show here)
systemctl --user restart pink        # pick up a new binary or clear a stuck state
systemctl --user stop pink           # stop the server (removal is on next login)
```

Windows:

```powershell
Get-ScheduledTask -TaskName Pink | Get-ScheduledTaskInfo   # last run result
Get-Content "$env:LOCALAPPDATA\Pink\pink.log" -Tail 50     # logs (port conflicts show here)
Stop-ScheduledTask -TaskName Pink                          # stop the server
Start-ScheduledTask -TaskName Pink                         # start it again
```

- **No LAN address / phone can't connect**: make sure the laptop is on WiFi or the phone
  hotspot; Windows may need the firewall prompt allowed for Private networks.
- **Toast click doesn't open the folder**: clicking the toast body is best-effort on
  unpackaged Windows apps; files are still saved in `~/Drops/<date>/` and the **Open
  folder** button on the toast works where the body click is ignored.

## Usage

### First time

1. Show the QR code: click the Pink icon in the panel (Linux), or run `pink open` /
   click **Pink** in the Start Menu (Windows). The QR page only answers on loopback.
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
| Token | 256-bit hex: `~/.config/pink/token` (Linux), `%APPDATA%\pink\token` (Windows) | `pink/src/auth.rs` |
| Max upload | 50 MB per request | `pink/src/lib.rs` (`MAX_UPLOAD_BYTES`) |
| App ID | `io.github.harikahono.Pink` | `pink/src/notify.rs`, `pink-applet/src/main.rs`, `justfile` |
| Accent color | `#FE2A85` | `pink/src/web/index.html`, `pink/src/web/qr.html` |
| Windows log | `%LOCALAPPDATA%\Pink\pink.log` | `pink/src/lib.rs` (`log_path_for`) |

Collision handling appends ` (1)`, ` (2)`, … before the extension. Empty or traversal-like
names are rejected. Dotfiles are never listed or served.

## Development

```bash
cargo test --workspace          # Linux: auth, storage, routes, notifications, applet
cargo test -p pink              # macOS/Windows: server only (applet is Linux-only)
cargo run -p pink               # server only, prints "Pink listening on port 7465"
cargo run -p pink-applet        # applet (needs COSMIC panel env; use just install instead)
```

To run the applet while developing against `cargo run -p pink`, stop the service first
(`systemctl --user stop pink`) so port `7465` is free. On Windows, build with
`cargo build -p pink`; `just install` stays the Linux source-install path.

Repository layout:

```text
pink/               axum server + embedded UI (web/index.html, web/qr.html)
pink-applet/        libcosmic panel applet (Linux) + service/task resources
assets/             logo source, raster icons, favicon, traced symbolic SVG
docs/               README diagram (how-it-works.png + editable .excalidraw)
openspec/           specs and changes (proposal, design, tasks)
scripts/            install/uninstall for Linux (sh) and Windows (ps1)
justfile            build / run / install / uninstall (source build, Linux)
```

The first build pulls the libcosmic dependency tree (~500 MB into `~/.cargo`) and takes a
few minutes; `cargo clean` afterwards frees several GB of `target/`. Specs live in
`openspec/specs/` (`transfer-api`, `panel-applet`, `server-lifecycle`, `distribution`;
`portable-core` and `qr-access` arrive when `pink-all-os` is archived).

> [!WARNING]
> `pink` binds `0.0.0.0:7465` over plain HTTP. That is fine on a home WiFi or personal
> hotspot; avoid untrusted networks, since the token and files travel unencrypted on the
> LAN.
