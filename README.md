# PC Power Monitor

Aplikasi desktop Windows (Tauri 2: backend Rust + WebView2) untuk memantau konsumsi daya PC secara realtime, lengkap dengan grafik, summary biaya listrik, dan history harian.

## Download

Unduh exe portable terbaru di [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest) (`PC-Power-Monitor-0.4.0.exe`, ~9,5 MB).

## Fitur

- Daya realtime tiap 2 detik: CPU package power (LibreHardwareMonitor), GPU power (`nvidia-smi`), baseline komponen lain.
- Grafik daya 24 jam dan 7 hari (rata-rata per jam); garis putus saat app mati/sleep.
- Summary: kWh & Rp hari ini, kWh & Rp bulan ini, rata-rata, puncak, terendah.
- History harian (retensi 90 hari) + tombol reset.
- Pengaturan: tarif PLN (preset 450/900/1300-2200/3500 VA), baseline, TDP, sumber Auto/Manual.
- Tombol **Pasang LHM / Nyalakan LHM** di app saat LHM belum aktif: satu kali izin admin (UAC), app download & extract LHM v0.9.6 (kalau belum ada), tulis config CPU-only + web server, daftarkan autostart elevated, lalu jalankan. Status langsung jadi `Live · Sensor (LHM)` tanpa restart.
- Tray icon, mulai otomatis saat Windows nyala (opsional, tersembunyi di tray).

## Prasyarat

- Windows 10/11 x64 + WebView2 Runtime (sudah ada di Windows 11).
- [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases) jalan sebagai admin dengan **Options → Remote Web Server → Run** (port 8085) untuk membaca CPU package power. Tanpa ini, CPU diestimasi dari beban × TDP. Paling gampang: klik tombol **Pasang LHM / Nyalakan LHM** di app (butuh internet saat pasang + izin admin sekali). Panduan manual bergambar: [docs/lhm-setup.md](docs/lhm-setup.md).
- GPU NVIDIA + `nvidia-smi` di PATH untuk daya GPU asli (tanpa itu GPU = 0).

## Pakai

Double-click `dist/PC Power Monitor 0.4.0.exe` (portable, tidak perlu install). Butuh WebView2 Runtime.

Kalau status masih `Estimasi · LHM tidak terdeteksi`, klik tombol di bar bawah header (`Pasang LHM` kalau belum terpasang, `Nyalakan LHM` kalau sudah ada) lalu setujui prompt admin Windows. LHM dipasang di `C:\Tools\LibreHardwareMonitor` dan otomatis jalan tiap login.

## Development

```bash
npm install
npm run dev          # tauri dev
npm run build        # tauri build (installer NSIS di src-tauri/target/release/bundle)
npm test             # test logika calc (node --test)
cargo test --manifest-path src-tauri/Cargo.toml   # test backend Rust
cargo build --release --manifest-path src-tauri/Cargo.toml   # exe portable: src-tauri/target/release/pc-power-monitor.exe
```

Frontend ada di `renderer/` (HTML/CSS/JS yang sama dengan versi Electron), backend di `src-tauri/src/main.rs` (sensor, store, kalkulasi, tray, autostart, IPC).

## Data

Disimpan di `%APPDATA%\pc-power-monitor\` (sama dengan versi Electron, history lama tetap terbaca):
- `history.jsonl` — satu baris `{t, w, cpu, gpu}` per sampel 2 detik.
- `config.json` — tarif, baseline, TDP, sumber, watt manual.

## Cara hitung

- Daya total = `cpuW + gpuW + baselineW` (atau watt manual).
- Energi tiap sampel: `w × dt / 3.6e9` kWh (`dt` = selisih waktu aktual ke sampel sebelumnya; jeda > 10 detik dihitung 0).
- Biaya = total kWh × tarif.
- `Rp/jam` dan `Rp/hari` di layar = proyeksi dari daya saat ini, bukan tagihan aktual.

## Pemakaian resource

Diukur 2026-12-30 di i5-10400F (12 thread), 24 GB RAM, Windows 11, app jalan di background (sampel 2 detik, sumber `Sensor (LHM)`), rata-rata 10 detik idle:

| Proses | CPU (% total) | CPU (% 1 core) | RAM (private) | RAM (working set) | Exe |
|---|---:|---:|---:|---:|---:|
| PC Power Monitor 0.3.0 (Tauri: main + 6 proses WebView2) | 0,10% | 1,25% | ~232 MB | ~378 MB | 9,4 MB |
| — proses utama Rust saja | | | ~7–8 MB | ~35–37 MB | |
| PC Power Monitor 0.2.0 (Electron, 5 proses) — historis | 0,05–0,2% | 0,6–2,3% | ~276 MB | ~920 MB | 89,5 MB |
| LibreHardwareMonitor (default semua sensor, interval 1 detik) | 0,27–0,35% | 3–4% | ~203 MB | ~156 MB | |
| LibreHardwareMonitor (hanya CPU, interval 2 detik) | 0,01% | 0,15% | ~26 MB | ~84 MB | |

- Di Tauri, sebagian besar RAM ada di proses WebView2 (runtime bersama Windows), bukan di proses Rust. Exe 9,5× lebih kecil; RAM private total ~16% lebih hemat dari Electron.
- Working set dijumlah antar proses bisa dobel (memori bersama dihitung per proses); private bytes lebih dekat ke RAM nyata.
- LHM lebih berat dari app-nya sendiri karena membaca semua sensor (CPU, GPU, disk, network) tiap ~1 detik. Kalau cuma butuh CPU Package, sensor lain bisa dimatikan di LHM (lihat [docs/lhm-setup.md](docs/lhm-setup.md) langkah 7).
- Disk: `history.jsonl` ~51 byte/sampel → ~2,1 MB/hari (sampel 2 detik nonstop) → maksimal ~190 MB setelah retensi 90 hari.
- App tidak menyimpan data di luar `%APPDATA%\pc-power-monitor\`.

## Batasan

- Angka CPU/komponen adalah estimasi (kecuali CPU Package dari LHM); akurasi dinding asli butuh smart plug (mis. Shelly Plus Plug S).
- Waktu saat app mati/sleep tidak dihitung.

## Lisensi

MIT — lihat [LICENSE](LICENSE).
