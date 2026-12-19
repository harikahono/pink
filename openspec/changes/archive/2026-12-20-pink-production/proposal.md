# Proposal

## Why

Pink MVP works, tapi baru bisa dipakai satu orang yang punya rustup, mau build libcosmic
dari source (~500 MB), dan kebetulan pakai COSMIC. Server mati bareng applet, jadi "hidup"
hanya selama panel login. Supaya simple dan ringan ini bisa dipakai orang lain: server
harus jadi layanan yang idup sendiri, dan install harus tidak butuh toolchain Rust.

## What Changes

- **Phase 1 - lifecycle:** Pink server pindah dari child process applet ke **systemd user
  service** (`pink.service`): autostart saat login, restart sendiri kalau crash atau
  port kepepet, log di journal. Applet berhenti spawn/own server dan jadi pemantau:
  QR + status icon dari probe ke server. **BREAKING**: tanpa `systemctl --user enable
  --now pink`, server tidak jalan lagi (applet tidak lagi menyalakannya).
- **Phase 2 - distribusi:** prebuilt binary di GitHub Releases (x86-64 dan arm64 Linux)
  plus install script satu baris. Orang install Pink tanpa rustup, tanpa build deps
  libcosmic, tanpa `just`.
- `just install` tetap ada sebagai jalur dev (source build), dan ikut memasang unit
  systemd + enable-nya.
- Out of scope: `.deb`/Flatpak/AUR, PWA/`share_target`, HTTPS, multi-user, delete/rename
  file, config file, `linger` (start tanpa login).

## Capabilities

### New Capabilities

- `server-lifecycle`: umur Pink server di luar applet - systemd user service, autostart
  saat login, restart saat crash, port conflict, log, dan status "server hidup" yang bisa
  diprobes client mana pun.
- `distribution`: cara orang memasang Pink tanpa toolchain Rust - artifact release per
  arsitektur, install script, apa yang terpasang, dan uninstall.

### Modified Capabilities

- `panel-applet`: requirement "Applet owns the server lifecycle" berubah - kepemilikan
  server pindah ke `server-lifecycle`; applet hanya membaca token, menghitung alamat LAN,
  menampilkan QR, dan merefleksikan status server (probe) di icon dan popup.

## Impact

- `pink-applet/src/main.rs`: buang spawn/PDEATHSIG/logika restart; tambah probe status.
- Unit file baru `pink.service` (di `pink-applet/resources/` atau root), `justfile`
  update (install unit + enable), README update (install & dev flow).
- `pink`: tambah lib target (`lib.rs`) buat konstanta bersama (`PORT`, token path,
  locale check) yang dipakai kedua binary; perilaku server tidak berubah.
- CI baru: GitHub Actions release workflow (matrix x86-64/arm64) + script install.
- Specs terdampak: `panel-applet` (delta), `server-lifecycle` (baru), `distribution`
  (baru). `transfer-api` tidak berubah.