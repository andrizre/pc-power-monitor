# PC Power Monitor

[![Release](https://img.shields.io/github/v/release/mharits197/pc-power-monitor)](https://github.com/mharits197/pc-power-monitor/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-lightgrey)](#persyaratan)

Aplikasi desktop Windows untuk memantau konsumsi daya PC secara realtime dan memperkirakan biaya listriknya. Ditulis dengan Rust native (iced): satu binary portable, tanpa installer, tanpa WebView2.

## Tampilan

![Tab Pantau](docs/images/monitor.png)

| Riwayat | Pengaturan |
|---|---|
| ![Tab Riwayat](docs/images/history.png) | ![Tab Pengaturan](docs/images/settings.png) |

## Download

Ambil exe portable terbaru di halaman [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest) (`PC-Power-Monitor-<versi>.exe`, sekitar 8 MB). Tidak perlu install, cukup jalankan file-nya.

## Fitur

- **Daya realtime tiap 2 detik** — CPU package power (LibreHardwareMonitor), GPU power (`nvidia-smi`), dan baseline komponen lain.
- **Grafik daya** — 24 jam (bucket per menit) dan 7 hari (rata-rata per jam), garis putus saat app mati/sleep, hover crosshair + tooltip, garis rata-rata.
- **Ringkasan biaya** — kWh dan Rp hari ini, kWh dan Rp bulan ini, rata-rata, puncak, terendah.
- **History harian** — retensi 90 hari, bisa di-reset dari app.
- **Pengaturan** — tarif PLN (preset 450/900/1300–2200/3500 VA), baseline komponen, TDP CPU (auto-detect dari nama prosesor + override manual), sumber daya Auto/Manual.
- **Pasang LHM sekali klik** — kalau LibreHardwareMonitor belum aktif, tombol **Pasang LHM / Nyalakan LHM** di app mengurus download, konfigurasi CPU-only + web server, autostart elevated, dan menjalankan LHM. Cukup setujui izin admin sekali; status langsung `Live · Sensor (LHM)` tanpa restart.
- **Cek update** — otomatis saat start lewat GitHub Releases API, tombol **CEK UPDATE** di Pengaturan, badge di top bar kalau ada versi baru.
- **Tray & autostart** — klik kiri tray untuk toggle, tooltip watt live, menu Tampilkan/Keluar; opsi mulai otomatis saat Windows nyala (tersembunyi di tray); single instance.

## Persyaratan

- Windows 10/11 x64.
- [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases) jalan sebagai admin dengan **Options → Remote Web Server → Run** (port 8085) untuk membaca CPU package power. Tanpa ini, watt CPU diestimasi dari beban × TDP. Paling mudah: klik tombol **Pasang LHM / Nyalakan LHM** di app (butuh internet saat pasang dan izin admin sekali). Panduan manual bergambar ada di [docs/lhm-setup.md](docs/lhm-setup.md).
- GPU NVIDIA dengan `nvidia-smi` di PATH untuk daya GPU asli (tanpa itu GPU dihitung 0).

## Pakai

1. Jalankan `PC-Power-Monitor-<versi>.exe`.
2. Kalau status masih `Estimasi · LHM tidak terdeteksi`, klik **Pasang LHM** (belum terpasang) atau **Nyalakan LHM** (sudah ada) di kotak peringatan struk, lalu setujui prompt admin Windows. LHM dipasang di `C:\Tools\LibreHardwareMonitor` dan otomatis jalan tiap login.
3. Atur tarif PLN, baseline, dan sumber daya di tab **Pengaturan** kalau perlu.

## Cara hitung

- Daya total = `cpuW + gpuW + baselineW` (atau watt manual).
- Energi tiap sampel: `w × dt / 3.6e9` kWh (`dt` = selisih waktu aktual ke sampel sebelumnya; jeda lebih dari 10 detik dihitung 0).
- Biaya = total kWh × tarif.
- `Rp/jam` dan `Rp/hari` di layar adalah proyeksi dari daya saat ini, bukan tagihan aktual.

**Baseline komponen (W)** adalah daya komponen yang tidak diukur sensor: motherboard, RAM, SSD/HDD, fan, dan kerugian PSU. Nilai default 50 W. Kalau punya watt meter stopkontak, kalibrasi saat idle: `baseline = watt dinding − CPU − GPU`.

**TDP CPU (W)** adalah batas daya CPU. Dipakai hanya saat LHM mati untuk estimasi `CPU ≈ beban CPU × TDP`. Saat LHM live, watt CPU diambil dari sensor CPU Package Power dan TDP diabaikan. TDP dideteksi otomatis dari nama prosesor; matikan checkbox di Pengaturan untuk mengisi manual.

## Data

Disimpan di `%APPDATA%\pc-power-monitor\`:

- `history.jsonl` — satu baris `{t, w, cpu, gpu}` per sampel 2 detik.
- `config.json` — tarif, baseline, TDP, sumber, watt manual.

App tidak menyimpan data di luar folder tersebut dan tidak mengirim data ke mana pun.

## Pemakaian resource

Diukur di i5-10400F (12 thread), 24 GB RAM, Windows 11, app jalan di background (sampel 2 detik, sumber `Sensor (LHM)`):

| CPU (% total) | CPU (% 1 core) | RAM (private) | RAM (working set) | Exe |
|---:|---:|---:|---:|---:|
| 0,25% | 2,97% | ~234 MB | ~154 MB | ~8,1 MB |

- Saat jendela disembunyikan ke tray: CPU ~0,16% total.
- LHM lebih berat dari app-nya sendiri kalau membaca semua sensor; untuk hemat, batasi ke CPU Package (lihat [docs/lhm-setup.md](docs/lhm-setup.md) langkah 7).
- Disk: `history.jsonl` ~51 byte/sampel → ~2,1 MB/hari (sampel 2 detik nonstop) → maksimal ~190 MB setelah retensi 90 hari.

## Batasan

- Angka CPU/komponen adalah estimasi, kecuali CPU Package dari LHM. Untuk akurasi dinding asli dibutuhkan smart plug atau watt meter stopkontak (mis. Shelly Plus Plug S).
- Waktu saat app mati atau PC sleep tidak dihitung.

## Development

```bash
cargo test                # test unit (calc, store, sensors, lhm, update)
cargo build               # debug: target/debug/pc-power-monitor.exe
cargo build --release     # exe portable: target/release/pc-power-monitor.exe
```

Struktur: `src/app.rs` (state, view, update), `src/ui/theme.rs` (token warna/font), `src/ui/chart.rs` (grafik canvas), `src/ui/mod.rs` (scallop, garis putus, dotted leader), `src/calc.rs`, `src/store.rs`, `src/sensors.rs`, `src/lhm.rs`, `src/update.rs`, `src/platform.rs`. Token desain ada di [DESIGN.md](DESIGN.md).

## Kontribusi & laporan

Issue dan pull request terbuka untuk siapa saja: [github.com/mharits197/pc-power-monitor/issues](https://github.com/mharits197/pc-power-monitor/issues). Kalau menemukan bug, sertakan versi Windows, CPU/GPU, dan langkah reproduksinya. Saran fitur juga dipersilakan.

## Lisensi

MIT — lihat [LICENSE](LICENSE).
