# PC Power Monitor

[![Release](https://img.shields.io/github/v/release/mharits197/pc-power-monitor)](https://github.com/mharits197/pc-power-monitor/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-lightgrey)](#persyaratan)

Aplikasi desktop Windows untuk memantau konsumsi daya PC secara realtime dan memperkirakan biaya listriknya. Dibangun dengan Rust native (iced): satu binary portable, tanpa installer, tanpa WebView2.

## Tampilan

![Tab Pantau](docs/images/monitor.png)

| Riwayat | Pengaturan |
|---|---|
| ![Tab Riwayat](docs/images/history.png) | ![Tab Pengaturan](docs/images/settings.png) |

## Download

Unduh exe portable terbaru di halaman [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest) (`PC-Power-Monitor-<versi>.exe`, sekitar 8 MB). Tidak memerlukan instalasi; cukup jalankan file tersebut.

## Fitur

- **Daya realtime setiap 2 detik** — CPU package power (LibreHardwareMonitor), GPU power (`nvidia-smi`), dan baseline komponen lain.
- **Grafik daya** — 24 jam (bucket per menit) dan 7 hari (rata-rata per jam), garis putus saat aplikasi berhenti atau PC sleep, hover crosshair dengan tooltip, serta garis rata-rata.
- **Ringkasan biaya** — kWh dan Rp hari ini, kWh dan Rp bulan ini, rata-rata, puncak, dan terendah.
- **History harian** — retensi 90 hari, dapat di-reset dari aplikasi.
- **Pengaturan** — tarif PLN (preset 450/900/1300–2200/3500 VA), baseline komponen, TDP CPU (deteksi otomatis dari nama prosesor dengan opsi override manual), dan sumber daya Auto/Manual.
- **Pemasangan LHM sekali klik** — jika LibreHardwareMonitor belum aktif, tombol **Pasang LHM / Nyalakan LHM** di aplikasi akan mengunduh, mengonfigurasi mode CPU-only beserta web server, mendaftarkan autostart elevated, lalu menjalankannya. Cukup setujui izin administrator satu kali; status berubah menjadi `Live · Sensor (LHM)` tanpa restart.
- **Pemeriksaan update** — otomatis saat aplikasi dimulai melalui GitHub Releases API, tombol **CEK UPDATE** di Pengaturan, dan badge di top bar jika tersedia versi baru.
- **Tray dan autostart** — klik kiri tray untuk menampilkan/menyembunyikan jendela, tooltip menampilkan watt live, menu Tampilkan/Keluar; opsi mulai otomatis saat Windows dinyalakan (tersembunyi di tray); single instance.

## Persyaratan

- Windows 10/11 x64.
- [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases) berjalan sebagai administrator dengan **Options → Remote Web Server → Run** (port 8085) untuk membaca CPU package power. Tanpa ini, watt CPU diestimasi dari beban × TDP. Cara termudah: klik tombol **Pasang LHM / Nyalakan LHM** di aplikasi (memerlukan internet saat pemasangan dan izin administrator satu kali). Panduan manual bergambar tersedia di [docs/lhm-setup.md](docs/lhm-setup.md).
- GPU NVIDIA dengan `nvidia-smi` di PATH untuk daya GPU aktual (tanpa itu GPU dihitung 0).

## Penggunaan

1. Jalankan `PC-Power-Monitor-<versi>.exe`.
2. Jika status masih `Estimasi · LHM tidak terdeteksi`, klik **Pasang LHM** (belum terpasang) atau **Nyalakan LHM** (sudah ada) di kotak peringatan struk, lalu setujui prompt administrator Windows. LHM dipasang di `C:\Tools\LibreHardwareMonitor` dan otomatis berjalan setiap login.
3. Atur tarif PLN, baseline, dan sumber daya di tab **Pengaturan** bila diperlukan.

## Cara perhitungan

- Daya total = `cpuW + gpuW + baselineW` (atau watt manual).
- Energi tiap sampel: `w × dt / 3.6e9` kWh (`dt` = selisih waktu aktual ke sampel sebelumnya; jeda lebih dari 10 detik dihitung 0).
- Biaya = total kWh × tarif.
- `Rp/jam` dan `Rp/hari` di layar adalah proyeksi dari daya saat ini, bukan tagihan aktual.

**Baseline komponen (W)** adalah daya komponen yang tidak diukur sensor: motherboard, RAM, SSD/HDD, fan, dan kerugian PSU. Nilai default 50 W. Jika tersedia watt meter stopkontak, kalibrasi saat idle: `baseline = watt dinding − CPU − GPU`.

**TDP CPU (W)** adalah batas daya CPU. Nilai ini hanya dipakai saat LHM tidak aktif untuk estimasi `CPU ≈ beban CPU × TDP`. Saat LHM aktif, watt CPU diambil dari sensor CPU Package Power dan TDP diabaikan. TDP dideteksi otomatis dari nama prosesor; nonaktifkan checkbox di Pengaturan untuk mengisi secara manual.

## Data

Disimpan di `%APPDATA%\pc-power-monitor\`:

- `history.jsonl` — satu baris `{t, w, cpu, gpu}` per sampel 2 detik.
- `config.json` — tarif, baseline, TDP, sumber, dan watt manual.

Aplikasi tidak menyimpan data di luar folder tersebut dan tidak mengirim data ke pihak mana pun.

## Penggunaan resource

Diukur pada i5-10400F (12 thread), 24 GB RAM, Windows 11, aplikasi berjalan di background (sampel 2 detik, sumber `Sensor (LHM)`):

| CPU (% total) | CPU (% 1 core) | RAM (private) | RAM (working set) | Exe |
|---:|---:|---:|---:|---:|
| 0,25% | 2,97% | ~234 MB | ~154 MB | ~8,1 MB |

- Saat jendela disembunyikan ke tray: CPU ~0,16% total.
- LHM lebih berat daripada aplikasi ini jika membaca semua sensor; untuk menghemat resource, batasi ke CPU Package (lihat [docs/lhm-setup.md](docs/lhm-setup.md) langkah 7).
- Disk: `history.jsonl` ~51 byte/sampel → ~2,1 MB/hari (sampel 2 detik nonstop) → maksimal ~190 MB setelah retensi 90 hari.

## Batasan

- Angka CPU dan komponen merupakan estimasi, kecuali CPU Package dari LHM. Untuk akurasi sesuai daya dinding, diperlukan smart plug atau watt meter stopkontak (mis. Shelly Plus Plug S).
- Waktu saat aplikasi tidak berjalan atau PC sleep tidak dihitung.

## Development

```bash
cargo test                # test unit (calc, store, sensors, lhm, update)
cargo build               # debug: target/debug/pc-power-monitor.exe
cargo build --release     # exe portable: target/release/pc-power-monitor.exe
```

Struktur: `src/app.rs` (state, view, update), `src/ui/theme.rs` (token warna/font), `src/ui/chart.rs` (grafik canvas), `src/ui/mod.rs` (scallop, garis putus, dotted leader), `src/calc.rs`, `src/store.rs`, `src/sensors.rs`, `src/lhm.rs`, `src/update.rs`, `src/platform.rs`. Token desain tersedia di [DESIGN.md](DESIGN.md).

## Kontribusi dan laporan

Issue dan pull request terbuka untuk siapa saja melalui [halaman Issues](https://github.com/mharits197/pc-power-monitor/issues). Saat melaporkan bug, sertakan versi Windows, CPU/GPU, serta langkah-langkah yang menyebabkan masalah muncul. Usulan fitur dan masukan lain dapat disampaikan melalui Issues yang sama.

## Lisensi

MIT — lihat [LICENSE](LICENSE).
