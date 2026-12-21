# Proposal

## Why

Pink works on Linux only: the server runs behind a COSMIC applet + systemd user unit
and the release ships Linux binaries with a `sh` install script. The server itself is
already portable Rust; only paths, notifications, opening folders, locale, service
lifecycle, and packaging are Linux-bound. To let anyone on Windows, macOS, or Linux
use Pink, those five edges need per-OS adapters and per-OS install/lifecycle.

## What Changes

- **Portable core**: replace Linux-only pieces with cross-platform adapters - config
  and token path via `dirs` (Linux `~/.config/pink/token` unchanged, macOS
  `~/Library/Application Support/pink/token`, Windows `%APPDATA%\pink\token`), desktop
  notifications via `notify-rust` with click-to-open (best-effort on Windows), opening
  files/URLs via `opener`, locale via `sys-locale`. `~/Drops` stays `$HOME/Drops` on
  every OS. On Windows the server logs to `%LOCALAPPDATA%\Pink\pink.log` itself and the
  release build uses the GUI subsystem so the logon task shows no console window.
- **QR access without COSMIC**: new `pink open` subcommand probes the server and opens
  a loopback-only `GET /qr` page that renders the LAN QR code (SVG) in the browser.
  The COSMIC applet stays Linux-only and keeps using the same shared helpers.
- **Per-OS lifecycle**: a Windows Task Scheduler logon task (repeating trigger as
  watchdog, battery/limit settings overridden) next to the existing systemd user unit;
  macOS LaunchAgent is planned but deferred. No Windows Service (session 0 cannot show
  toasts or UI).
- **Per-OS distribution**: release artifacts for Windows x64 now, macOS arm64 + x64
  deferred, next to Linux x86-64/arm64; `install.ps1`/`uninstall.ps1` for Windows
  (per-user install, Start Menu shortcut running `pink open` + AUMID for toasts, PATH
  entry, task registration). `just install` stays the source build path; `install.sh`
  macOS branch is deferred.
- **CI**: new test workflow covers Linux and Windows now (non-Linux jobs build/test
  `-p pink` only; libcosmic applet is Linux-only); macOS jobs are deferred with the
  macOS tasks.
- Out of scope: HTTPS, cloud relay, mobile native apps, Windows Service, tray app
  cross-platform, code signing/notarization, auto-update, `.msi`/`.dmg`.

## Capabilities

### New Capabilities

- `portable-core`: platform paths for config/token and drops, native notifications
  with click action, opening files/URLs, and locale detection across Linux, macOS,
  and Windows.
- `qr-access`: `pink open` and the loopback-only QR page that lets any desktop OS show
  the phone QR without the COSMIC applet.

### Modified Capabilities

- `server-lifecycle`: login autostart, crash restart, port-conflict logging, and
  probe behavior become per-OS (systemd user unit, launchd LaunchAgent, Task Scheduler
  logon task).
- `distribution`: release artifacts and install/uninstall cover Windows and macOS in
  addition to Linux; checksums and data-preserving uninstall stay universal.
- `transfer-api`: token location follows the platform config directory; arrival
  notification is a native desktop notification instead of `notify-send` specifically.

## Impact

- `pink/src/lib.rs`: `dirs`-based paths, `sys-locale`, shared `local_ip()`,
  `open_path()`, notifier abstraction.
- `pink/src/notify.rs`: `notify-rust` + action click → `opener`, run on a dedicated OS
  thread per notification; `AppState.notify_bin` goes away.
- `pink/src/main.rs`: `pink open` subcommand, `/qr` route with `ConnectInfo` loopback
  check, QR HTML asset, Windows log file and GUI subsystem release build.
- `pink/src/web/qr.html`: new embedded QR page.
- `pink-applet/src/main.rs`: use `pink::local_ip()` / `pink::open_path()`.
- `pink-applet/resources/`: Windows task XML template (macOS plist deferred).
- `scripts/install.ps1`, `scripts/uninstall.ps1`; `scripts/install.sh` macOS branch is
  deferred.
- `.github/workflows/ci.yml` new; `.github/workflows/release.yml` gains the Windows x64
  job (macOS jobs deferred).
- Cargo deps: `dirs`, `notify-rust`, `opener`, `sys-locale`, `qrcode`.
- README: per-OS install, troubleshooting, requirements.