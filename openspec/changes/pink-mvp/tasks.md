# Tasks

## 1. Environment and assets

- [x] 1.1 Install Rust via rustup and verify `cargo --version` and `rustc --version` succeed
- [x] 1.2 Install system packages (`libwayland-dev libxkbcommon-dev pkg-config cmake libfontconfig-dev libfreetype-dev libexpat1-dev just libnotify-bin potrace`) and verify `just --version`, `notify-send --version`, and `potrace --version` succeed
- [x] 1.3 Generate app icons from `pink_logo.jpeg` with Pillow (512/256/192/128 PNG and `favicon.ico`) and trace `pink-symbolic.svg` with potrace, then verify every PNG opens in Pillow, the ICO has multiple sizes, and the SVG uses `currentColor`

## 2. Server crate `pink`

- [x] 2.1 Create the Cargo workspace with crates `pink` and `pink-applet`, add axum/tokio to `pink`, and verify `cargo build -p pink` succeeds and `GET /` returns the placeholder page
- [x] 2.2 Implement token load/create in `~/.config/pink/token` (mode 0600) and the `/?t=` cookie middleware (`HttpOnly; SameSite=Lax`); verify unit tests pass for token generation, valid-token redirect with cookie, invalid-token rejection, and unauthenticated `401` on all data routes
- [x] 2.3 Implement storage helpers (sanitize filename, `name (1).ext` dedupe, `.part` atomic rename, day folder from local date); verify unit tests pass for traversal stripping, empty-name `400`, `(1)`/`(2)` suffixes, and dotfile exclusion
- [x] 2.4 Implement `POST /upload` multipart batch handling with a 50 MB request limit and a dated JSON response; verify a two-file upload lands both files in `~/Drops/<today>/` and an oversized request is rejected with nothing stored
- [x] 2.5 Implement `GET /api/files` (date groups newest first, entries with name/date/size/mtime/url) and `GET /f/<date>/<name>` (download with traversal rejection); verify unit and curl checks cover ordering, hidden dotfiles, valid download, and rejected traversal
- [x] 2.6 Build the embedded single-page UI (multi-file picker, drag and drop, progress, dated list with image thumbnails, `id`/`en` copy from `navigator.language`, `prefers-color-scheme`, `#FE2A85` accent, no delete/rename/preview); verify in the browser that upload progress and thumbnails work and that language and theme follow the device
- [ ] 2.7 Add best-effort `notify-send` notification per batch with a `default` action opening the day folder; verify one notification per batch, clicking it opens `~/Drops/<today>`, and uploads still return `201` when `notify-send` is absent from `PATH`
- [x] 2.8 Hardcode bind `0.0.0.0:7465` with a clear port-conflict error; verify starting while another process holds `7465` exits non-zero and names port `7465`

## 3. Applet crate `pink-applet`

- [x] 3.1 Scaffold `pink-applet` with libcosmic (git, `default-features = false`, features `applet` and `qr_code`), desktop entry with `X-CosmicApplet=true`/`NoDisplay=true` and app ID `io.github.harikahono.Pink`, symbolic icon, and metainfo; verify `cargo build -p pink-applet` succeeds and `just install` places the desktop entry, icons, and binary under `~/.local`
- [ ] 3.2 Implement server child spawn with `PR_SET_PDEATHSIG` and unexpected-exit restart; verify `pink` runs on port `7465` when the applet starts, terminates when the applet process ends, restarts after a manual kill, and shows an error state when port `7465` is occupied
- [ ] 3.3 Implement default-route IPv4 detection, token read, URL construction, and QR display in the popup, recomputed on each popup open, with no URL text in the popup; verify the popup shows only a scannable QR that resolves to `http://<ip>:7465/?t=<token>` for the laptop's active address
- [ ] 3.4 Implement popup actions Open in browser and Open ~/Drops, with no copy-URL or start/stop control; verify Open in browser launches the XDG default browser (Firefox on this machine) with the bootstrap URL and Open ~/Drops opens the drops folder
- [ ] 3.5 Select popup copy from `LANG`/`LC_MESSAGES` (Indonesian for `id*`, otherwise English); verify both by launching with each locale
- [ ] 3.6 Add `just` build/install/uninstall recipes for user-level install; verify a fresh `just install` makes Pink appear in COSMIC Settings, Desktop, Panel, Configure applet, and `just uninstall` removes the installed files

## 4. Integration and docs

- [ ] 4.1 Run the end-to-end phone flow: add the applet to the panel, scan the popup QR with Android, add the page to the home screen, upload a screenshot batch, and confirm files land in `~/Drops/<today>/`, thumbnails and downloads work from phone and laptop, and the notification opens the day folder
- [x] 4.2 Update `README.md` for the final behavior (port `7465`, token login, `just install` steps, applet flow, superseded roadmap) and verify the documented steps match the actual commands
- [ ] 4.3 Run `cargo test --workspace` and `openspec validate pink-mvp --strict` and verify both pass

## Workflow follow-up

- Review the implementation diff, then archive the change and verify the archived specs.
