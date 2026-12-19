# Design

## Context

See proposal.md - Why. Current state: the COSMIC applet spawns `pink` as a child
(`PR_SET_PDEATHSIG`), restarts it with an inline uptime/fail-count policy
(`pink-applet/src/main.rs`, `Message::Tick`), and reports "port in use" itself.
Install is source-only (`just install` needs rustup + libcosmic build deps). The server
binary itself is fine and stays the same; constants `PORT` and token path are duplicated
across both crates today.

## Goals / Non-Goals

**Goals:**
- Server lifecycle independent of the applet and desktop shell (works on GNOME/KDE,
  survives applet removal, restarts on crash).
- Install for a non-developer: one command, no Rust toolchain, x86-64 + arm64.
- One owner per concern: systemd owns the process, applet only observes.

**Non-Goals:**
- No `linger` (boot without login), no `.deb`/Flatpak/AUR, no config file, no HTTPS,
  no multi-user, no change to `transfer-api` behavior.

## Decisions

### 1. systemd user service, not a system service
`~/.config/systemd/user/pink.service`, enabled with `systemctl --user enable --now`.
Matches the existing `~/.local` user-level install, needs no root, and the token/drops
live in `$HOME`. Alternative (system service + sudo) rejected: root install diverges
from `~/.local/bin` paths and the per-user token.

Unit contents (installed by both `just install` and the release script):

```ini
[Unit]
Description=Pink LAN file drop server

[Service]
ExecStart=%h/.local/bin/pink
Restart=on-failure
RestartSec=2

[Install]
WantedBy=default.target
```

`Restart=on-failure` replaces the applet's hand-rolled restart policy (the
`started_at`/`fail_count` logic in `Message::Tick` gets deleted). Port conflict keeps
the server's existing exit-with-message behavior; systemd surfaces it in the journal.

### 2. Applet becomes an observer (single owner)
The applet keeps: QR popup (token + LAN IP), two actions, locale strings. It drops:
spawn, PDEATHSIG, restart policy, child process tracking. Status comes from probing
`GET http://127.0.0.1:7465/` on the existing 1-second Tick subscription - success plus
a Pink marker in the body (the unauthenticated page) means running; anything else means
error state with an id/en "server is not running" message.

Alternative (applet spawns only when the unit is absent) rejected: two owners produce a
fourth state ("who owns the server?") that neither the user nor the tests can pin down.
Dev flow instead: `cargo run -p pink` for the server, `just install` wires the service.

### 3. Shared constants via `pink/src/lib.rs`
`pink` gains a lib target exposing `PORT`, `token_path()`/`config_dir()`/`home_dir()`,
and `lang_is_id()`; `pink-applet` depends on `pink` and deletes its copies. This kills
the silent-drift class from the code review (QR pointing at the wrong port or token
path). `home_dir()` unifies on the server's behavior (HOME required; systemd always
sets it, so the applet's `/` fallback disappears).

### 4. Release artifacts: tag-triggered GitHub Actions, native arm64 runner
`.github/workflows/release.yml` on `v*` tags: matrix `ubuntu-latest` (x86-64) +
`ubuntu-24.04-arm` (arm64), install the same apt build deps as the README,
`cargo build --release -p pink -p pink-applet`, publish `pink-<arch>`,
`pink-applet-<arch>` plus `SHA256SUMS` to the release. Native runners beat cross
compilation: libcosmic's system deps make cross builds fragile.

### 5. Install script: `scripts/install.sh` (+ `scripts/uninstall.sh`)
`curl -fsSL https://raw.githubusercontent.com/harikahono/pink/main/scripts/install.sh | sh`
- Detects arch via `uname -m` (x86_64/aarch64; anything else exits with an error).
- Resolves the newest release via the GitHub API, verifies the checksum, installs both
  binaries to `~/.local/bin`, unit, desktop entry, icons (same file list as `justfile`).
- Runs `systemctl --user daemon-reload && systemctl --user enable --now pink`.
- Warns (does not fail) when `notify-send` or `xdg-open` are missing.
- `uninstall.sh` reverses it, keeps `~/Drops` and the token.

`justfile` keeps working for developers and gains the unit install + enable steps, so
both paths converge on the same installed state (distribution spec).

### 6. Applet probe implementation detail
Reuse the existing `Subscription` Tick; replace the `child.try_wait()` branch with a
probe call. `ServerStatus::Failed(String)` collapses to `Down` (the reason string was
only ever "port in use", now a journal fact, not applet state). Existing applet tests
(locale strings) stay valid; add a probe-state unit test with the probe fn injected.

## Risks / Trade-offs

- [Non-Pink process holds port 7465] -> probe checks the Pink marker in the response
  body, not just TCP connect; wrong server shows as error state.
- [Applet removal now keeps the server running] -> intended; README documents
  `systemctl --user stop pink` to stop it. Surprise factor for existing users only.
- [libcosmic CI build is slow (~500 MB deps per job)] -> acceptable; both jobs run in
  parallel, cache `~/.cargo` via actions/cache.
- [arm64 runner availability] -> `ubuntu-24.04-arm` is GA; if it flakes, x86-64-only
  release still ships and arm64 users can wait a rerun.
- [No systemd on exotic distros] -> install script checks `command -v systemctl` and
  exits with a clear error instead of half-installing.
- [Server dies while laptop sleeps / network changes] -> unchanged from MVP; QR
  recomputes on popup open.

## Migration Plan

1. Apply phase 1: rerun `just install` (installs unit, enables service); applet update
   drops spawn. Existing token and `~/Drops` untouched.
2. Apply phase 2: push tag `v0.7.0` (or next), CI publishes, README switches the
  headline install to the script.
3. Rollback: `git revert` + `systemctl --user disable --now pink` restores the applet
  era; no data migration involved.

## Open Questions

- `linger` for boot-without-login (headless use): deferred; would be a one-line unit
  change plus a spec scenario when someone actually needs it.