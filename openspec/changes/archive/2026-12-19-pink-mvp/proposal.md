# Proposal

## Why

Moving screenshots and files between an Android phone and a Pop!_OS laptop currently
means messaging yourself on WhatsApp: an account, a cloud round-trip, and manual saving.
Pink gives a local, offline transfer endpoint that the phone reaches from its browser via
a QR code, with a COSMIC panel applet as the always-available control point, so sending a
screenshot takes a few taps and no account or internet.

## What Changes

- New Rust HTTP server binary `pink` (axum + tokio) with an embedded web UI. Listens on
  hardcoded port `7465`, stores uploads under `~/Drops/YYYY-MM-DD/`, and emits a desktop
  notification through `notify-send` (best effort).
- Token-protected access: a per-install 128-bit token in `~/.config/pink/token`; the QR
  bootstrap URL sets an `HttpOnly; SameSite=Lax` cookie; every data route requires it.
- Web UI: multi-file upload with drag and drop, and a file list grouped by date with image
  thumbnails; each item links to its download.
- New COSMIC panel applet binary `pink-applet` (libcosmic, software-rendered, no `wgpu`):
  panel status icon and a popup with QR, URL, Copy URL, Open ~/Drops, and Open in browser.
  The applet spawns and owns the `pink` server for the login session; the server dies with
  the applet via `PR_SET_PDEATHSIG`.
- Install tooling for user-level install: `just` recipes, desktop entry with
  `X-CosmicApplet=true`, app ID `io.github.harikahono.Pink`, icons derived from the
  provided logo (raster app icons and a monochrome symbolic SVG for the panel).
- Out of scope: PWA/`share_target`, HTTPS, systemd service, deleting or renaming files,
  large preview modal, config file, automatic port selection.

## Capabilities

### New Capabilities

- `transfer-api`: HTTP server behavior covering token authentication, QR bootstrap cookie,
  batch upload rules (sanitization, naming, size limit, atomic write), file listing and
  download, and arrival notification.
- `panel-applet`: COSMIC panel applet behavior covering server lifecycle ownership, status
  icon, popup contents and actions, automatic LAN address selection, and device-following
  language and theme.

### Modified Capabilities

(none)

## Impact

- New Cargo workspace with crates `pink` (server) and `pink-applet` (panel applet), plus
  `justfile` and icon/desktop resources.
- New user-level files at runtime: `~/.config/pink/token`, `~/Drops/<date>/`; installed
  files under `~/.local/bin` and `~/.local/share/{applications,icons,metainfo}`.
- Build environment needs Rust (rustup), COSMIC build dependencies, `just`, `libnotify-bin`,
  and `potrace`.
- Supersedes the README roadmap: the panel applet replaces manual launch and absorbs the
  former systemd and terminal-QR milestones.
