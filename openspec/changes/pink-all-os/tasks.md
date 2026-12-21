# Tasks

Scope now: portable core + QR access + Windows lifecycle/installer/CI + Linux regression.
macOS tasks stay in this change marked `[~] deferred` and are picked up in a later change.

## 1. Portable core (pink server di 3 OS)

- [ ] 1.1 Tambah dep `dirs`, `sys-locale`, `opener`, `notify-rust` di `pink/Cargo.toml`; `pink/src/lib.rs`: `config_dir()`/`home_dir()` pakai `dirs`, `token_path()` = `<config_dir>/pink/token`, `lang_is_id()` pakai `sys-locale` (fallback env). Verifikasi: `cargo test -p pink` hijau; di Linux path token tetap `~/.config/pink/token`.
- [ ] 1.2 Pindahin `local_ip()` dari applet ke `pink/src/lib.rs`; applet pakai `pink::local_ip()` dan `pink::open_path()` (`opener`). Verifikasi: `cargo test --workspace` hijau; `cargo build -p pink-applet`.
- [ ] 1.3 `pink/src/notify.rs`: ganti spawn `notify-send`/`xdg-open` dengan `notify-rust` di thread OS terpisah per notif (`std::thread::spawn`): `show()` lalu `wait_for_action` → `opener::open(day_dir)` (upload gak ketahan); Windows `.app_id("io.github.harikahono.Pink")`; `AppState` ganti `notify_bin` dengan seam `Notifier` (Noop buat test). Verifikasi: test notif pakai Noop hijau; `notify_batch` manual di Linux muncul notif dan klik buka folder.
- [ ] 1.4 Pastikan kode tidak ada yang Linux-only selain `cfg(unix)` yang sudah ada (`PermissionsExt`, mode 0600); `cargo check -p pink --target x86_64-pc-windows-gnu` atau CI Windows. Verifikasi: CI job Windows hijau.
- [ ] 1.5 Windows log + subsystem: `cfg(windows)` tulis `eprintln!` ke `%LOCALAPPDATA%\Pink\pink.log` (append, best-effort); release build pakai `#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]`. Verifikasi: unit test path log; `cargo build --release -p pink` di Windows CI hijau.

## 2. QR access tanpa COSMIC

- [ ] 2.1 Tambah dep `qrcode`; `GET /qr` di router publik: cek `ConnectInfo<SocketAddr>` loopback (non-loopback → 403 tanpa token), render `pink/src/web/qr.html` dengan QR SVG `http://<lan-ip>:7465/?t=<token>`; bahasa dari header `Accept-Language` server (`id*` → Indonesia, lainnya Inggris), tema `prefers-color-scheme`, accent `#FE2A85`. Verifikasi: test loopback 200 + payload QR benar, test non-loopback 403 tanpa token, test `Accept-Language` id/en.
- [ ] 2.2 `pink open` subcommand (`std::env::args`): probe `http://127.0.0.1:7465/`; kalau hidup `opener::open("http://127.0.0.1:7465/qr")`, kalau mati print pesan port dan exit 1. Verifikasi: unit test arg parsing; manual `pink open` di Linux buka browser.
- [ ] 2.3 `axum::serve` pakai `into_make_service_with_connect_info::<SocketAddr>()`; test existing `/` dan `/upload` tetap hijau. Verifikasi: `cargo test -p pink` hijau.

## 3. Lifecycle + installer per OS

- [~] 3.1 (deferred, macOS) `pink-applet/resources/io.github.harikahono.Pink.plist` (RunAtLoad, KeepAlive `{SuccessfulExit:false}`, ThrottleInterval 10, log `~/Library/Logs/pink.log`, EnvironmentVariables PATH/HOME); `scripts/install.sh` branch `uname -s` Darwin: download `pink-macos-{aarch64,x86_64}`, checksum, tulis plist, `launchctl bootstrap gui/$(id -u)`, kickstart; uninstall → `bootout`. Verifikasi: script `sh -n`; di Mac asli login → server hidup, kill → hidup lagi.
- [ ] 3.2 Windows: `pink-applet/resources/io.github.harikahono.Pink.task.xml` (LogonTrigger InteractiveToken, repetition 1 menit IgnoreNew, AllowStartIfOnBatteries, DontStopIfGoingOnBatteries, ExecutionTimeLimit PT0S, action `pink.exe` polos — log ditulis binary); `scripts/install.ps1` + `uninstall.ps1`: download exe ke `%LOCALAPPDATA%\Programs\Pink`, PATH user, Start Menu shortcut dengan target `pink.exe open` + `System.AppUserModel.ID` = `io.github.harikahono.Pink`, registry `HKCU\Software\Classes\AppUserModelId\io.github.harikahono.Pink`, `Register-ScheduledTask` dari XML, start; uninstall kebalikan (jaga Drops + token). Verifikasi: di Windows asli install → server hidup tanpa jendela console; kill proses → hidup lagi ≤2 menit; shortcut Start Menu buka QR page; uninstall jaga Drops + token.
- [ ] 3.3 Pastikan pesan port conflict muncul di log Windows (`%LOCALAPPDATA%\Pink\pink.log`); test unit untuk pesan error. Verifikasi: test hijau + manual log berisi "port 7465".

## 4. CI + rilis

- [ ] 4.1 `.github/workflows/ci.yml` baru: Linux `cargo test --workspace` + clippy; Windows `cargo test -p pink` + clippy (`cargo clippy -p pink --all-targets -- -D warnings`); cache cargo. Tanpa macOS (deferred). Verifikasi: PR/push hijau di 2 job.
- [ ] 4.2 `.github/workflows/release.yml`: tambah job Windows x64 (`-p pink` saja), upload `pink-windows-x86_64.exe` + task XML template; `SHA256SUMS` cover semua; job Linux tetap. Job macOS (`pink-macos-{aarch64,x86_64}`, plist) deferred. Verifikasi: tag tes → release berisi Linux + Windows asset, checksum OK.
- [~] 4.3 (deferred, macOS) `scripts/install.sh` deteksi `uname -s` Darwin + `uname -m` aarch64 → asset macOS; verifikasi regresi Linux dari `file://` lokal tetap jalan → bagian Linux tetap dicek di 6.2.

## 5. Dokumentasi

- [ ] 5.1 README: Requirements & Installation per OS (Linux + Windows; macOS deferred), `pink open` buat non-COSMIC, troubleshooting Windows (`%LOCALAPPDATA%\Pink\pink.log` + firewall note + toast click best-effort), dev build non-Linux `cargo build -p pink`. Verifikasi: instruksi dijalankan sesuai.

## 6. Verifikasi integrasi

- [ ] 6.1 `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` nol warning di Linux; `cargo test -p pink` hijau di CI Windows.
- [ ] 6.2 Alur penuh di mesin ini: `just install` → service jalan → `pink open` buka QR page → scan QR → upload → notif + klik buka folder; `GET /qr` dari LAN 403.
- [~] 6.3 (deferred, macOS) Uji manual di macOS asli.
- [ ] 6.4 Uji manual di Windows asli: install, login autostart, crash restart, toast + klik, shortcut Start Menu buka QR page, uninstall jaga data.

## Workflow follow-up

- Review change, lalu archive (`openspec archive pink-all-os`) setelah macOS selesai atau pindahkan task deferred ke change macOS terpisah.
- Tag `v0.8.0` buat rilis Linux + Windows pertama.
