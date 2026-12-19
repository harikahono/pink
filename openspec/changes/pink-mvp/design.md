# Design

## Context

See `proposal.md` for motivation and `specs/transfer-api/spec.md` plus
`specs/panel-applet/spec.md` for behavior contracts. The repo currently holds only
`README.md` and the OpenSpec scaffolding; there is no code yet.

Environment constraints (verified on the target Pop!_OS 24.04 COSMIC machine):

- No Rust toolchain installed (`cargo`, `rustc`, `rustup` missing).
- `notify-send` missing; `avahi-browse` and `openspec` present.
- ImageMagick, Inkscape, rsvg-convert, potrace missing; Python 3 with Pillow 10.2 present.
- COSMIC panel applets are libcosmic applications launched by `cosmic-panel` from a
  desktop entry with `X-CosmicApplet=true`. `libcosmic` renders with software
  (`softbuffer`) unless the `wgpu` feature is enabled, and `wgpu` inside hosted applets
  is broken by the panel's `WAYLAND_SOCKET` injection (pop-os/cosmic-panel#596).
- libcosmic applet memory scales with installed fonts and icon themes
  (pop-os/cosmic-applets#723), not with applet logic.

## Goals / Non-Goals

**Goals:**
- Two small Rust binaries from one Cargo workspace: `pink` (server) and `pink-applet`.
- Zero runtime configuration: fixed port `7465`, fixed folder `~/Drops`, one token file.
- User-level install with `just`, no root, no systemd, no daemon manager.
- Minimal dependency surface; plain embedded HTML/CSS/JS with no build step.

**Non-Goals:**
- HTTPS, PWA/`share_target`, APK, systemd unit, config file, auto port selection.
- File delete/rename, preview modal, search, history database, multi-user.
- Protocol compatibility with LocalSend/AirDrop.

## Decisions

### Workspace layout: two crates, one workspace
`pink/` (axum server) and `pink-applet/` (libcosmic applet) share only the token path,
port constant, and QR crate. Keeping them separate crates avoids pulling libcosmic/iced
into the server build and lets the server be tested without a Wayland session.
Alternative rejected: single binary with subcommands — would compile libcosmic into the
server and couple release cycles.

### Server stack and routes
`axum` + `tokio`, web UI embedded with `include_str!`. Routes: `GET /?t=<token>`
(bootstrap), `GET /` (placeholder page when unauthenticated, UI when authenticated),
`POST /upload`, `GET /api/files`, `GET /f/<date>/<name>`. No templates, no database;
listing reads the filesystem per request (fast enough for a personal drops folder).
Alternative rejected: separate frontend build — unnecessary for one page.

### Auth: persistent token + HttpOnly cookie
Token is 32 random bytes hex-encoded in `~/.config/pink/token` (mode `0600`), generated
on first server start, persisted so the home-screen icon and QR stay valid across
restarts. `GET /?t=<token>` sets an `HttpOnly; SameSite=Lax` cookie and redirects to `/`.
Every data route checks the cookie through one axum middleware. No CSRF token needed
because cross-origin pages cannot read the token and therefore cannot obtain the cookie.
Alternatives rejected: per-start random token (breaks saved icon), no auth (drive-by
uploads and LAN peers can read `~/Drops`), `Origin` checks alone.

### Storage rules
Path: `~/Drops/YYYY-MM-DD/<name>` using local date (`chrono::Local`). Sanitization takes
the client filename's basename, strips path separators, `..`, and control characters,
and rejects empty results (`400`). Collisions use `name (1).ext`, `name (2).ext` before
the extension, matching Telegram/browser convention. Each upload streams into a dotfile
in the destination folder and is renamed into place when complete; listing skips
dotfiles. Batch limit 50 MB per request via `DefaultBodyLimit::max`, so one request maps
to one notification and one progress bar. Alternatives rejected: flat `~/Drops`
(accumulates forever), timestamp prefix (less searchable), no dedupe (silent overwrite).

### Arrival notification
`notify-send -a Pink -i pink --action 'default=Open folder' "Pink" "<summary>"` spawned
detached after a successful batch; a small tokio task waits for the action on stdout and
runs `xdg-open ~/Drops/YYYY-MM-DD` when the user clicks. Missing binary or non-zero exit
is ignored. Alternative rejected: auto-opening the folder (steals focus).

### Applet ownership of the server
The applet spawns `pink` (resolved next to the applet binary, or from `PATH`) with
`prctl(PR_SET_PDEATHSIG, SIGTERM)` in `pre_exec`, so the server cannot outlive the
applet even if the applet is killed; no orphan can hold port `7465`. The applet polls
child status and restarts it if it exits unexpectedly while the applet lives. Alternative
rejected: systemd `--user` service — more files and IPC, and server would run without the
panel; alternative rejected: custom supervision in the applet without PDEATHSIG — leaves
orphans on panel restart.

### Address selection and QR
The applet derives the LAN IPv4 address by opening a UDP socket to a public address
without sending packets (kernel picks the default-route source address). No interface
picker. The QR encodes `http://<ip>:7465/?t=<token>`; token is read from the token file
after the server has created it. QR is rendered with libcosmic's `qr_code` feature
(`iced/qr_code`) inside the popup. Address and QR are recomputed each time the popup
opens so network changes are picked up without extra subscriptions.

### Popup actions and default browser
The popup offers only Open in browser and Open ~/Drops; the URL is encoded in the QR and
not printed as text, so the QR is the single source of the address. Open in browser spawns
`xdg-open <bootstrap-url>`; the XDG default handler (`x-scheme-handler/http`, e.g.
`firefox.desktop` on the target machine) selects the browser, so no browser is hardcoded
and other machines use their own default. A copy-URL button was dropped after first
testing because opening the browser directly is the actual task. Alternative rejected:
resolving and hardcoding a browser binary from `xdg-settings` — `xdg-open` already does
that and handles the desktop-entry Exec line.

### libcosmic applet configuration
`libcosmic` from git with `default-features = false, features = ["applet", "qr_code"]`
(pinned by `Cargo.lock`); `applet` already enables `winit`, `wayland`, `tokio`,
`multi-window`, `cosmic-panel-config`, `ron`, `autosize`, and `rustix`. Explicitly no
`wgpu` (broken in hosted applets and heavier); no `a11y`, `x11`, or `dbus-config`.
Language is chosen from `LANG`/`LC_MESSAGES` with a two-table string map instead of
`i18n-embed` fluent files. Popup uses native COSMIC widgets so theme color follows the
desktop automatically.

### Branding and install assets
App ID `io.github.harikahono.Pink`. Raster icons (512/256/192/128 PNG + `favicon.ico`)
are generated from `pink_logo.jpeg` with Pillow; `pink-symbolic.svg` is traced from a
thresholded version with potrace and recolored with `currentColor`. Install via `just`:
binaries to `~/.local/bin`, desktop entry (`X-CosmicApplet=true`, `NoDisplay=true`),
icons and metainfo to `~/.local/share`. The desktop entry and metainfo are generated by
`xdgen` at build time following the COSMIC template. Web UI accent `#FE2A85`, light/dark
via `prefers-color-scheme`, copy via `navigator.language` (`id*` → Indonesian, else
English).

## Risks / Trade-offs

- [libcosmic memory use varies with fonts/icon themes installed] → keep features slim
  (no wgpu, software rendering); measure after build; acceptable because applet must be
  native to show a QR popup in the panel.
- [libcosmic API moves fast; `cargo generate` template may drift] → commit `Cargo.lock`,
  pin libcosmic to the locked revision; template used only as reference.
- [QR inside libcosmic popup may render poorly depending on font/rendering path] →
  `iced/qr_code` widget avoids text-glyph QR; verify at first build, fallback to an SVG
  image widget.
- [Notification click action depends on COSMIC's freedesktop notification server
  supporting `default` action] → confirm during manual test; if unsupported, plain
  notification still works, and the confirmation popup retains Open ~/Drops.
- [Server can hang waiting on `notify-send` action] → each notification handler is a
  detached task, one process per batch, never blocks upload responses.
- [Port `7465` taken by another process] → applet shows error state with message; user
  frees the port; port is a compile-time constant shared by both crates.
- [Pillow/potrace output for symbolic icon may look rough] → acceptable until an SVG
  source exists; icon can be replaced without code change.

## Migration Plan

Greenfield: no data or existing code to migrate. `README.md` roadmap is updated after
apply to match the applet-based flow; OpenSpec specs become the source of truth on
archive. Rollback is deleting `~/.local/bin/pink*`, the desktop entry, icons, and
removing the applet from the panel.

## Open Questions

- Exact RSS of `pink-applet` on this machine (depends on installed fonts) — measured
  after first build; no design impact.
