# Design

## Context

See proposal.md - Why. The server (`pink/`) is axum + tokio + std and portable; the
Linux couplings are paths (`HOME`/XDG), notification (`notify-send`), opening
(`xdg-open`), locale (`LANG`), service (systemd user unit), and packaging
(`install.sh`, Linux-only CI). `pink-applet` (libcosmic) is Linux/COSMIC only and
stays so; it shares `pink`'s lib. Research notes from 2026-12-21 are summarized in the
decisions below.

## Goals / Non-Goals

**Goals:**
- One `pink` binary running on Linux, macOS, Windows with the same server behavior.
- QR code reachable on any desktop OS without the COSMIC applet (`pink open`).
- One-command install per OS, no Rust toolchain; login autostart + crash restart.
- Minimal new dependencies; reuse std where it suffices (`env::args`, `ToSocketAddrs`).

**Non-Goals:**
- No tray app, no GUI, no HTTPS, no mobile native apps, no Windows Service, no
  signing/notarization, no auto-update, no `.msi`/`.dmg`, no config file.

## Decisions

### 1. Platform adapters inside `pink/src/lib.rs` (+ `notify.rs`)
- **Paths**: crate `dirs` v7. `config_dir()` → Linux `~/.config` (same), macOS
  `~/Library/Application Support`, Windows `%APPDATA%`; token at `<config_dir>/pink/token`.
  `home_dir()` → `dirs::home_dir()`; drops stays `<home>/Drops` on all OS.
  Alternative (`directories` ProjectDirs): would nest `pink` under org/app names and
  change the Linux path; rejected.
- **Locale**: crate `sys-locale`, fallback to existing `LC_ALL`/`LANG` logic when None.
- **Open**: crate `opener` for file manager and URLs (replaces `xdg-open`).
- **Notify**: crate `notify-rust` 4.19: Linux D-Bus, macOS `NSUserNotificationCenter`
  (works from a plain CLI binary without a bundle; deprecated by Apple but functional),
  Windows WinRT toast. Use `.action("default", ...)` + `wait_for_action` →
  `opener::open(day_dir)`. On Windows set `.app_id("io.github.harikahono.Pink")`
  (AUMID); the installer registers it in `HKCU\Software\Classes\AppUserModelId` so the
  toast shows as Pink, not "Windows PowerShell".
  Alternative (`tauri-plugin-notification`): drags Tauri runtime; rejected.
- **Local IP**: `local_ip()` moves from applet into `pink` lib (UDP connect trick),
  shared by applet and `pink open`.
- **Notifier seam for tests**: `AppState` holds `notify: Arc<dyn Fn(&str, &[String], &Path)>`
  or a small `Notifier` trait; tests inject a no-op, production builds the native one.
  `AppState.notify_bin` is removed.

### 2. `pink open` + loopback `/qr`
- CLI: `pink` with first arg `open` (no `clap`; the only subcommand). Probe
  `GET http://127.0.0.1:7465/`; if down, print "pink: server is not running on port
  7465" and exit 1; if up, `opener::open("http://127.0.0.1:7465/qr")`.
- Route `GET /qr` in the unauthenticated router, guarded by peer address:
  `axum::serve` with `into_make_service_with_connect_info::<SocketAddr>()`, handler takes
  `ConnectInfo(addr)`; if `!addr.ip().is_loopback()` return `403`. Token and QR only
  render for loopback. Non-loopback sees no token.
- QR payload: `http://<lan-ip>:7465/?t=<token>`; rendered server-side as inline SVG
  with crate `qrcode` 0.14 (`code.render::<svg::Color>()`), embedded in `qr.html`
  (new `pink/src/web/qr.html`, `include_str!` like the main UI). Page follows browser
  language and `prefers-color-scheme`, accent `#FE2A85`, instructs "scan with your
  phone".
- The applet remains; it does not call `/qr`.

### 3. Per-OS lifecycle templates in `pink-applet/resources/`
- **macOS** `io.github.harikahono.Pink.plist` → `~/Library/LaunchAgents/`:
  `Label io.github.harikahono.Pink`, `ProgramArguments [<bin>/pink]`, `RunAtLoad true`,
  `KeepAlive {SuccessfulExit: false}` (restart on crash, stay stopped on clean quit),
  `ThrottleInterval 10`, `ProcessType Interactive`, `LimitLoadToSessionType Aqua`,
  `StandardOutPath/ErrorPath ~/Library/Logs/pink.log`, explicit `EnvironmentVariables`
  (`PATH`, `HOME`) because launchd does not inherit the shell env. Managed with
  `launchctl bootstrap gui/$(id -u) <plist>` / `bootout gui/$(id -u)/io.github.harikahono.Pink`
  (`load`/`unload` are deprecated).
  macOS 15+ Local Network Privacy exempts listening for incoming connections (per
  Apple TN3179), so no `.app` bundle is planned; if a real Mac shows a prompt, the
  fallback is a minimal `.app` + `NSLocalNetworkUsageDescription` +
  `AssociatedBundleIdentifiers` (deferred, not in tasks).
- **Windows** `io.github.harikahono.Pink.task.xml`:
  `LogonTrigger` for the current user (`InteractiveToken`), action `pink.exe`,
  settings: `MultipleInstancesPolicy IgnoreNew`, `DisallowStartIfOnBatteries false`,
  `StopIfGoingOnBatteries false`, `ExecutionTimeLimit PT0S`, and a repetition trigger
  every 1 minute indefinitely = watchdog (Task Scheduler's `RestartOnFailure` does
  not fire on non-zero process exits). Deleted with `Unregister-ScheduledTask`.
  A Windows Service is rejected: session 0 cannot toast or show UI.
- **Logs**: Linux keeps the journal. macOS uses launchd's `StandardOutPath`. Windows
  redirects stderr to `%LOCALAPPDATA%\Pink\pink.log` (either via the task action
  wrapper `cmd /c pink.exe >> log 2>&1` or logging inside the binary when
  `PINK_LOG` is set; design picks the task action wrapper to keep the binary simple).
- Port-conflict message stays as-is (`cannot bind 0.0.0.0:7465 ... is port 7465 already in use?`).

### 4. Release CI + installers
- `.github/workflows/release.yml` jobs: Linux (`ubuntu-latest`, `ubuntu-24.04-arm`,
  build `-p pink -p pink-applet`), macOS (`macos-latest` arm64 → `pink-macos-aarch64`,
  `macos-15-intel` → `pink-macos-x86_64`, build `-p pink`), Windows
  (`windows-latest` → `pink-windows-x86_64.exe`, build `-p pink`). Shared resources +
  plist/task XML published once; `SHA256SUMS` covers all.
- Test matrix (new `.github/workflows/ci.yml`): Linux `cargo test --workspace` +
  clippy; macOS arm64/x64 + Windows `cargo test -p pink` (applet excluded, libcosmic is
  Linux-only). `--workspace` on non-Linux fails, so the workflow uses `-p pink`.
- `scripts/install.sh`: branch on `uname -s` (Linux/Darwin) and `uname -m`
  (x86_64/aarch64); downloads the matching asset; checksum check against the matching
  lines; Linux installs applet files + systemd unit (existing behavior); macOS writes
  the plist to `~/Library/LaunchAgents/`, `launchctl bootstrap`, `kickstart`.
- `scripts/install.ps1`: download `pink-windows-x86_64.exe`, copy to
  `%LOCALAPPDATA%\Programs\Pink\pink.exe`, add to user PATH (`[Environment]::SetEnvironmentVariable`
  via `HKCU\Environment`), create Start Menu shortcut with `System.AppUserModel.ID` =
  `io.github.harikahono.Pink` (for toasts), register AUMID registry key (DisplayName,
  IconUri), register the logon task with the XML template, start it. `uninstall.ps1`
  reverses it; `~/Drops` and `%APPDATA%\pink\token` are kept. Windows Firewall note in
  README (allow Private when prompted on first bind).
- `justfile`: unchanged for Linux dev (`just install`); README says non-Linux builds
  with `cargo build -p pink`.

### 5. Dependencies
`dirs = "7"`, `notify-rust = "4"`, `opener = "2"`, `sys-locale = "0.3"`,
`qrcode = "0.14"`. All small, widely used; no Tauri/GTK added to `pink`.

## Risks / Trade-offs

- [Windows toast click actions only work while the toast is visible] -> acceptable;
  notification still shows and file is stored; README notes.
- [Task Scheduler watchdog granularity is 1 minute] -> acceptable for a personal tool;
  if a faster restart is wanted, add `pink --watch` later (not in scope).
- [macOS `NSUserNotificationCenter` is deprecated] -> works today from a CLI binary;
  if a future macOS removes it, move to `UNUserNotificationCenter` inside a `.app`
  bundle (would change distribution).
- [macOS Local Network prompt may still appear on some versions] -> the install
  script prints a hint; the bundle fallback is documented but deferred.
- [Windows Defender Firewall prompt on first bind] -> README instructs to allow on
  Private networks; no admin-elevated firewall rule is installed.
- [Windows ARM64 not built] -> not requested; add `windows-11-arm` later if needed.
- [Existing Linux users] -> token path and drops unchanged; systemd unit unchanged;
  no migration needed.
- [CI macOS minutes cost] -> repository is public, standard runners are free; keep the
  matrix to 2 macOS jobs.

## Migration Plan

1. Land portable core + `/qr` + `pink open` first; Linux behavior unchanged (token,
   drops, service); existing installs keep working after `just install`.
2. Add macOS/Windows templates, installers, CI matrix; release next tag `v0.8.0`.
3. Rollback: revert the tag and reinstall the previous assets; no data migration
   (`~/Drops` and token paths on Linux are unchanged).

## Open Questions

- Windows toast attribution for an unpackaged app: verify whether the HKCU AUMID key
  alone gives "Pink" (no shortcut) or if the Start Menu shortcut is required; the
  installer creates both, so either answer works. Verify on a real Windows machine.