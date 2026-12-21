# Tasks

## 1. Portable core (pink server di 3 OS)

- [ ] 1.1 Tambah dep `dirs`, `sys-locale`, `opener`, `notify-rust` di `pink/Cargo.toml`; `pink/src/lib.rs`: `config_dir()`/`home_dir()` pakai `dirs`, `token_path()` = `<config_dir>/pink/token`, `lang_is_id()` pakai `sys-locale` (fallback env). Verifikasi: `cargo test -p pink` hijau; di Linux path token tetap `~/.config/pink/token`.
- [ ] 1.2 Pindahin `local_ip()` dari applet ke `pink/src/lib.rs`; applet pakai `pink::local_ip()` dan `pink::open_path()` (`opener`). Verifikasi: `cargo test --workspace` hijau; `cargo build -p pink-applet`.
- [ ] 1.3 `pink/src/notify.rs`: ganti spawn `notify-send`/`xdg-open` dengan `notify-rust` + `wait_for_action` → `opener::open(day_dir)`; Windows `.app_id("io.github.harikahono.Pink")`; `AppState` ganti `notify_bin` dengan seam `Notifier` (Noop buat test). Verifikasi: test notif pakai Noop hijau; `notify_batch` manual di Linux muncul notif dan klik buka folder.
- [ ] 1.4 Pastikan kode tidak ada yang Linux-only selain `cfg(unix)` yang sudah ada (`PermissionsExt`, mode 0600); `cargo check -p pink --target x86_64-pc-windows-gnu` atau CI Windows. Verifikasi: CI job Windows hijau.

## 2. QR access tanpa COSMIC

- [ ] 2.1 Tambah dep `qrcode`; `GET /qr` di router publik: cek `ConnectInfo<SocketAddr>` loopback (non-loopback → 403 tanpa token), render `pink/src/web/qr.html` dengan QR SVG `http://<lan-ip>:7465/?t=<token>`; ikut bahasa browser + `prefers-color-scheme`, accent `#FE2A85`. Verifikasi: test loopback 200 + QR payload benar, test non-loopback 403 tanpa token.
- [ ] 2.2 `pink open` subcommand (`std::env::args`): probe `http://127.0.0.1:7465/`; kalau hidup `opener::open("http://127.0.0.1:7465/qr")`, kalau mati print pesan port dan exit 1. Verifikasi: unit test arg parsing; manual `pink open` di Linux buka browser.
- [ ] 2.3 `axum::serve` pakai `into_make_service_with_connect_info::<SocketAddr>()`; test existing `/` dan `/upload` tetap hijau. Verifikasi: `cargo test -p pink` hijau.

## 3. Lifecycle + installer per OS

- [ ] 3.1 macOS: `pink-applet/resources/io.github.harikahono.Pink.plist` (RunAtLoad, KeepAlive `{SuccessfulExit:false}`, ThrottleInterval 10, log `~/Library/Logs/pink.log`, EnvironmentVariables PATH/HOME); `scripts/install.sh` branch `uname -s` Darwin: download `pink-macos-{aarch64,x86_64}`, checksum, tulis plist, `launchctl bootstrap gui/$(id -u)`, kickstart; uninstall → `bootout`. Verifikasi: script `sh -n`; di Mac asli login → server hidup, kill → hidup lagi.
- [ ] 3.2 Windows: `pink-applet/resources/io.github.harikahono.Pink.task.xml` (LogonTrigger InteractiveToken, repetition 1 menit IgnoreNew, AllowStartIfOnBatteries, DontStopIfGoingOnBatteries, ExecutionTimeLimit PT0S, action via `cmd /c pink.exe >> %LOCALAPPDATA%\Pink\pink.log 2>&1`); `scripts/install.ps1` + `uninstall.ps1`: download exe ke `%LOCALAPPDATA%\Programs\Pink`, PATH user, Start Menu shortcut + `HKCU\Software\Classes\AppUserModelId\io.github.harikahono.Pink`, `Register-ScheduledTask` dari XML, start; uninstall kebalikan. Verifikasi: di Windows asli install → server hidup; kill proses → hidup lagi ≤2 menit; uninstall jaga Drops + token.
- [ ] 3.3 Pastikan pesan port conflict muncul di log macOS/Windows (log file); test unit untuk pesan error. Verifikasi: test hijau + manual log berisi "port 7465".

## 4. CI + rilis

- [ ] 4.1 `.github/workflows/ci.yml` baru: Linux `cargo test --workspace` + clippy; macOS (`macos-latest`, `macos-15-intel`) dan Windows (`windows-latest`) `cargo test -p pink`; cache cargo. Verifikasi: PR/ push hijau di 4 job.
- [ ] 4.2 `.github/workflows/release.yml`: tambah job build macOS arm64/x64 dan Windows x64 (`-p pink` saja), upload `pink-macos-{aarch64,x86_64}`, `pink-windows-x86_64.exe`, plist + task XML; `SHA256SUMS` cover semua; job Linux tetap. Verifikasi: tag tes → release berisi semua asset, `file` cek arsitektur, checksum OK.
- [ ] 4.3 `scripts/install.sh` deteksi `uname -s` + `uname -m` (Linux/Darwin; x86_64/aarch64; selain itu error dengan daftar yang didukung) dan pilih asset yang benar. Verifikasi: di Linux install dari `file://` lokal tetap jalan (regression), macOS diuji di 3.1.

## 5. Dokumentasi

- [ ] 5.1 README: Requirements & Installation per OS (Linux/macOS/Windows), `pink open` buat non-COSMIC, troubleshooting per OS (journalctl / `~/Library/Logs/pink.log` / `%LOCALAPPDATA%\Pink\pink.log`), catatan firewall Windows + macOS Local Network prompt, dev build non-Linux `cargo build -p pink`. Verifikasi: instruksi dijalankan sesuai.

## 6. Verifikasi integrasi

- [ ] 6.1 `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` nol warning di Linux; `cargo test -p pink` hijau di macOS + Windows (via CI).
- [ ] 6.2 Alur penuh di mesin ini: `just install` → service jalan → `pink open` buka QR page → scan QR → upload → notif + klik buka folder; `GET /qr` dari LAN 403.
- [ ] 6.3 Uji manual di macOS + Windows asli: install, login autostart, crash restart, toast + klik, uninstall jaga data.

## Workflow follow-up

- Review change, lalu archive (`openspec archive pink-all-os`).
- Tag `v0.8.0` buat rilis multi-OS pertama.