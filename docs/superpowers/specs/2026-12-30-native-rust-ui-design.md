# Rewrite UI ke Rust native (iced) — desain

Tanggal: 2026-12-30 · Status: disetujui · Target: v0.5.0

## Kenapa

Versi sekarang (v0.4.0): backend Rust + Tauri 2, tapi UI masih HTML/CSS/JS lewat WebView2. Dampaknya: ~6 proses WebView2 ikut jalan (RAM private total ~230 MB), butuh WebView2 Runtime, dan repo GitHub terbaca campur (Rust 42%, JS 31%, HTML 22%). Tujuan: aplikasi **100% Rust** — satu bahasa, satu binary, tanpa WebView — plus tampilan dan grafik yang lebih rapi.

## Tujuan

- Tidak ada HTML/CSS/JS/WebView di app yang dirilis. Satu binary Rust.
- Feature parity v0.4.0: live watt 2 detik, breakdown CPU/GPU/baseline, proyeksi Rp/jam & Rp/hari, grafik 24 jam & 7 hari, ringkasan hari/bulan ini + rata-rata/puncak, history harian 90 hari + reset, pengaturan (tarif + preset PLN, baseline, TDP, sumber Auto/Manual, watt manual), autostart, tray (klik kiri toggle, menu Tampilkan/Keluar), single instance, tombol Pasang/Nyalakan LHM.
- Data tetap di `%APPDATA%\pc-power-monitor\` — config & history lama terbaca.
- Tampilan baru hasil alur `impeccable`: arah visual **"Struk Token PLN"** (dipilih user dari 5 sketsa di `.impeccable/mocks/decision/`, sketsa terpilih `model-pick.html`), bukan salinan 1:1 HTML lama.
- Cek update: GitHub Releases API `https://api.github.com/repos/mharits197/pc-power-monitor/releases/latest`, bandingkan `CARGO_PKG_VERSION`; cek otomatis saat start + tombol di Pengaturan; badge/banner di top bar + Pengaturan; buka halaman rilis di browser; test unit compare versi tanpa jaringan.
- Grafik lebih rapi: tick sumbu Y angka bulat, grid horizontal halus, area + garis, hover crosshair + tooltip, jeda data (app mati/sleep) putus, toggle 24 Jam / 7 Hari, state kosong.
- Windows dulu (QA penuh di PC ini); arsitektur sensor disiapkan untuk Linux nanti.

## Non-tujuan

- Linux/macOS build sekarang (sensor Linux = pekerjaan terpisah setelah Windows stabil).
- Per-app power breakdown, MQTT, lintas platform (itu wilayah WattSeal).
- Mengubah rumus kWh/biaya atau format data history/config.
- Menghapus versi Tauri dari `master` sebelum versi native lulus QA.

## Pendekatan

1. **iced (dipilih)** — GUI native Rust gaya Elm, render GPU (wgpu), cross-platform. Semua UI di kode Rust (tanpa file bahasa lain). Chart digambar custom di `canvas` → kontrol penuh untuk grafik rapi. Trade-off: API lebih verbose, tray perlu crate terpisah (`tray-icon`) di thread sendiri.
2. **egui / eframe** — paling cepat jadi, `egui_plot` siap pakai. Ditolak: tampilan cenderung generik "tool/dev-app", sulit dibikin berkarakter.
3. **slint** — ringan, deklaratif, tapi UI ditulis di file `.slint` (DSL bahasa lain) → melanggar "tanpa bahasa lain". Ditolak.

## Arsitektur

Binary tunggal crate `pc-power-monitor` di root repo (bukan lagi di `src-tauri/`), modul:

- `src/main.rs` — entry, single instance, arg `--autostart` (mulai tersembunyi di tray), init iced.
- `src/core/calc.rs` — port dari `renderer/calc.js` + fungsi calc Rust yang sudah ada (kWh, biaya, summary, history, series 24h/7d) + test.
- `src/core/store.rs` — baca/tulis `config.json`, `history.jsonl`, validasi config, prune 90 hari + test.
- `src/core/sensors.rs` — trait `Sensors` per-OS; implementasi Windows: LHM (`http://127.0.0.1:8085/data.json`, CPU Package), `nvidia-smi` (GPU), CPU load (GetSystemTimes) untuk estimasi, fallback estimasi `load × TDP`. Linux stub `None` (disiapkan, bukan diaktifkan).
- `src/core/lhm.rs` — `apply_lhm_config`, `setup_result`, `run_lhm_setup`, script `lhm-setup.ps1` (`include_str!`) + test.
- `src/app.rs` — iced Application: state (config, live sample, summary, history, series, range, meta, form settings, lhm bar state), `Message`, `update`, `view`, `subscription`.
- `src/ui/` — `theme.rs` token warna/typografi/spacing tema Struk Token PLN, `chart.rs` (canvas custom: garis biru + area, garis putus rata-rata merah, hover crosshair + tooltip), `mod.rs` (canvas scallop tepi struk, garis putus, dotted leader).
- `src/platform.rs` — tray (`tray-icon`, thread sendiri + channel ke iced), autostart (`auto-launch`), single instance (`single-instance`), helper Windows.

Alur data:
- Worker polling di thread sendiri tiap 2 detik: baca sensor → hitung sampel → append `history.jsonl` → prune → kirim `Event::Sample` lewat channel ke UI (subscription iced). UI tidak pernah blocking.
- Event lain dari channel yang sama: tray click/menu, instance kedua.
- Aksi berat (LHM setup) di thread terpisah → kirim `Event::LhmDone(Result)`.
- Timer UI: refresh summary/history/series tiap 10 detik (atau tiap 5 sampel seperti sekarang); series diambil ulang saat toggle range atau setelah sampel baru.

## UI/UX

- Mode: **Operate** (app desktop yang dipakai berulang, dibaca sekilas).
- Arah visual: **Struk Token PLN** — kertas hangat `#E9E6DC`, struk `#F7F5EE` bertepi scallop, biru PLN `#0E3A8C` untuk top bar/grafik/judul, merah `#D62828` untuk rupiah/peringatan/garis rata-rata, font Barlow Condensed + Share Tech Mono. Token lengkap di `DESIGN.md` + `.impeccable/design.json`.
- Layout: top bar biru + garis merah 4px, kolom struk 392px (header, kotak peringatan + tombol LHM, hero watt 98px, garis putus-putus, dotted leader CPU/GPU/baseline/tarif, total, footer) dan kolom kanan (grafik, riwayat harian 3 baris, 3 kartu ringkasan Hari Ini/Bulan Ini/Puncak). Tab Riwayat dan Pengaturan memakai bahasa visual yang sama.
- Struktur informasi dipertahankan (bukan disalin): status pill + bar LHM, hero watt + proyeksi biaya, grafik daya (24 Jam / 7 Hari), ringkasan 4 stat, tabel history harian, form pengaturan, footer data path + lisensi.
- Jendela: 1100×760, minimum ~880×600, ikon app sama (`icons/icon.ico`/`png`), close → sembunyi ke tray (kecuali Keluar dari tray).
- State yang wajib ada: loading, estimasi (LHM mati), live LHM, manual, LHM memasang/menyiapkan/error, form tersimpan/error validasi per-field, history kosong, grafik kosong, konfirmasi reset history (dialog dalam app, bukan `window.confirm`).

## Perubahan repo & rilis

- Hapus: `src-tauri/` (kecuali pindah icons), `renderer/`, `test/calc.test.js`, `package.json`, `package-lock.json`, `build/icon.*` (sisa Electron).
- Tambah: crate root `Cargo.toml`, `src/`, `.github/workflows/release.yml` disesuaikan (tidak perlu npm/Node; `cargo test` + `cargo build --release`), asset exe `pc-power-monitor.exe` → `PC-Power-Monitor-<versi>.exe`.
- `docs/lhm-setup.md`, README, CHANGELOG diperbarui (stack Rust native, hapus bagian WebView/Tauri; panduan screenshot UI baru).
- Versi naik ke `0.5.0` di `Cargo.toml`.
- Branch `native-ui`; `master` (Tauri 0.4.0) tetap ada sampai versi native lulus QA, baru merge + tag `v0.5.0` (auto-release GitHub Actions build exe di runner).

## Edge case & risiko

- Tray + iced di Windows: `tray-icon` butuh message loop sendiri; dijalankan di thread terpisah, klik/menu kirim event ke iced. Kalau gagal, tray di-disable tanpa crash (app tetap jalan dengan window).
- Tutup jendela → sembunyi ke tray; Keluar → hentikan worker & tray lalu exit. `--autostart` mulai tersembunyi.
- Instance kedua → munculkan window instance pertama lalu exit.
- Sensor LHM mati di tengah jalan → status balik `Estimasi`, tidak crash.
- Grafik: data kosong → pesan; satu titik → titik + garis datar; gap > 30 detik (24h) / > 1.5 jam (7d) → segmen putus; resize → gambar ulang.
- LHM setup UAC batal / download gagal → pesan error di bar, tombol aktif lagi (perilaku v0.4.0 dipertahankan).
- CI: build iced di `windows-latest` (butuh MSVC + linker, sudah tersedia di runner). Exe lebih kecil dari 9,5 MB? diukur setelah build.
- RAM: target turun signifikan dari ~230 MB (diukur setelah build; bukan klaim sebelum diukur).

## Test & QA

- `cargo test`: semua test calc/store/config/lhm (port dari 11 test Rust + cakupan calc JS yang setara).
- QA manual Windows: live LHM & estimasi, tombol Pasang/Nyalakan LHM (LHM mati → Live), mode manual, simpan pengaturan + validasi error, reset history, toggle 24 Jam/7 Hari, hover tooltip, resize, tray klik kiri/menu, close→tray, autostart, single instance, `--autostart`.
- QA visual via `impeccable` (capture + finish review) dan cek `impeccable detect` bila relevan.
- Ukur ulang RAM/CPU/exe vs v0.4.0 dan update tabel README.

## Keputusan builder (dari builder check)

- **Migrasi v0.4.0 → v0.5.0:** data dir tetap sama; saat start, hapus entry autostart lama (registry Run milik Tauri, nama `com.harit.pcpower`) kalau ada dan menunjuk exe lama; autostart baru pakai `auto-launch`. Single-instance pakai kunci baru (`pc-power-monitor`); v0.4.0 dan v0.5.0 bisa jalan bersamaan hanya selama transisi — README/CHANGELOG minta keluar dari v0.4.0 dulu sebelum jalankan v0.5.0. QA upgrade: config + history lama harus terbaca.
- **Tray tooltip live watt** (`PC Power Monitor — xx W`) tetap parity: worker mengirim sampel ke thread tray juga (via channel), tooltip di-update tiap sampel; kalau tray gagal dibuat, app tetap jalan tanpa tray.

## Yang diputuskan vs tersisa

- Diputuskan user: framework iced; target Windows dulu; rewrite penuh tanpa WebView; tampilan dirombak lewat impeccable.
- Diputuskan builder: migrasi autostart lama dihapus otomatis + single-instance kunci baru; tray tooltip live watt ikut parity.
- Diputuskan user: arah visual **Struk Token PLN** (sketsa `model-pick.html`); tambah update checker.
- Tersisa: rilis v0.5.0 (merge `native-ui` → `master`, tag `v0.5.0`).
