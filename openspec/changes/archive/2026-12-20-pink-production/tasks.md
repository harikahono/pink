# Tasks

## 1. Konstanta bersama (fondasi phase 1)

- [x] 1.1 Buat `pink/src/lib.rs`: pindahin `PORT`, `config_dir()`/`home_dir()`/`token_path()` dari `auth.rs`, `lang_is_id()` dari `notify.rs`; `main.rs`/`auth.rs`/`notify.rs` pakai lib. Verifikasi: `cargo test --workspace` hijau, server identik.
- [x] 1.2 `pink-applet` depend ke `pink`: hapus salinan `home_dir`/`token_path`/`lang_is_id`/`locale_is_id` di applet, panggil `pink::` (test locale pindah ke pink, test `strings_for` tetap di applet). Verifikasi: `cargo test --workspace` hijau.

## 2. Systemd user service + install wiring

- [x] 2.1 Tambah unit `pink.service` (`ExecStart=%h/.local/bin/pink`, `Restart=on-failure`, `RestartSec=2`, `WantedBy=default.target`); `justfile` install: salin ke `~/.config/systemd/user/`, `daemon-reload`, `enable --now pink`; uninstall: disable + hapus. Verifikasi: `just install` lalu `systemctl --user status pink` active dan `curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:7465/` = 200.
- [x] 2.2 Crash recovery: bunuh proses pink (`pkill -f ~/.local/bin/pink`), tunggu >2 detik. Verifikasi: service restart sendiri, curl = 200 lagi, tanpa sentuhan user.

## 3. Applet jadi observer

- [x] 3.1 Buang spawn/PDEATHSIG/`child`/`started_at`/`fail_count`/restart policy dari `AppModel`; `ServerStatus` tinggal `Running`/`Down`. Verifikasi: `cargo build -p pink-applet` + test existing hijau.
- [x] 3.2 Probe status di Tick yang ada: `GET http://127.0.0.1:7465/`, hidup kalau 200 + marker Pink di body; fungsi probe di-inject biar ke-test. Icon normal vs error, popup bilang server tidak jalan. Verifikasi: unit test state probe; manual: stop service → icon error, start → normal.
- [x] 3.3 String id/en buat "server tidak jalan" (`strings_for` + test). Verifikasi: `cargo test -p pink-applet` hijau.

## 4. Dokumentasi phase 1

- [x] 4.1 README: bagian Installation (service wajib + enable), hapus klaim "removing the applet stops the server", tambah troubleshooting (`journalctl --user -u pink`, `systemctl --user stop pink`), dev flow (`cargo run -p pink` buat server). Verifikasi: instruksi README dijalankan sesuai.

## 5. Artefak rilis + install script (phase 2)

- [x] 5.1 `.github/workflows/release.yml`: trigger tag `v*`, matrix `ubuntu-latest` + `ubuntu-24.04-arm`, apt deps libcosmic, cache cargo, build `pink` + `pink-applet` release, `SHA256SUMS`, publish release. Verifikasi: tag tes → release berisi 4 binary + checksum; `file` nunjukin arsitektur bener.
- [x] 5.2 `scripts/install.sh` + `scripts/uninstall.sh`: deteksi `uname -m` (x86_64/aarch64, selain itu error), resolve newest release via GitHub API, verifikasi checksum, pasang binary+unit+desktop+icons (file list sama kayak justfile), `daemon-reload` + `enable --now`, warning kalau `notify-send`/`xdg-open` ilang, cek `command -v systemctl`. Verifikasi: uninstall lalu install di mesin ini → service jalan, applet files terpasang.
- [x] 5.3 README: headline install = `curl -fsSL .../install.sh | sh`; Requirements dipisah "pemakai" (tanpa rustup) vs "developer". Verifikasi: perintah di README jalan persis.

## 6. Verifikasi integrasi

- [x] 6.1 Alur penuh di mesin ini: install → service jalan → applet panel icon normal → scan QR → upload file → notifikasi muncul; lalu hapus applet dari panel → server tetap jalan. Verifikasi: semua langkah terjadi.
- [x] 6.2 `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` nol warning. Verifikasi: kedua perintah exit 0.

## Workflow follow-up

- Review change ini, lalu archive (`openspec archive pink-production`).
- Tag `v0.7.0` buat rilis pertama lewat workflow baru.