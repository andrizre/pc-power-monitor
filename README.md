# PC Power Monitor

Aplikasi desktop Windows **Rust native (iced)** untuk memantau konsumsi daya PC secara realtime, lengkap dengan grafik, summary biaya listrik, dan history harian. Satu binary, tanpa WebView2, tanpa HTML/CSS/JS.

## Download

Unduh exe portable terbaru di [Releases](https://github.com/mharits197/pc-power-monitor/releases/latest) (`PC-Power-Monitor-0.5.2.exe`, ~8,1 MB).

## Tampilan

![Tab Pantau](docs/images/monitor.png)

| Riwayat | Pengaturan |
|---|---|
| ![Tab Riwayat](docs/images/history.png) | ![Tab Pengaturan](docs/images/settings.png) |

## Fitur

- Daya realtime tiap 2 detik: CPU package power (LibreHardwareMonitor), GPU power (`nvidia-smi`), baseline komponen lain.
- Grafik daya 24 jam (bucket per menit) dan 7 hari (rata-rata per jam); garis putus saat app mati/sleep; hover crosshair + tooltip; garis rata-rata.
- Summary: kWh & Rp hari ini, kWh & Rp bulan ini, rata-rata, puncak, terendah.
- History harian (retensi 90 hari) + tombol reset.
- Pengaturan: tarif PLN (preset 450/900/1300-2200/3500 VA), baseline, TDP (auto-detect dari nama CPU + override manual), sumber Auto/Manual.
- Tombol **Pasang LHM / Nyalakan LHM** di app saat LHM belum aktif: satu kali izin admin (UAC), app download & extract LHM v0.9.6 (kalau belum ada), tulis config CPU-only + web server, daftarkan autostart elevated, lalu jalankan. Status langsung jadi `Live · Sensor (LHM)` tanpa restart.
- Cek update via GitHub Releases API: otomatis saat start, tombol **CEK UPDATE** di Pengaturan, badge di top bar kalau ada versi baru.
- Tray icon (klik kiri toggle, tooltip watt live, menu Tampilkan/Keluar), mulai otomatis saat Windows nyala (opsional, tersembunyi di tray), single instance.

## Prasyarat

- Windows 10/11 x64.
- [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases) jalan sebagai admin dengan **Options → Remote Web Server → Run** (port 8085) untuk membaca CPU package power. Tanpa ini, CPU diestimasi dari beban × TDP. Paling gampang: klik tombol **Pasang LHM / Nyalakan LHM** di app (butuh internet saat pasang + izin admin sekali). Panduan manual bergambar: [docs/lhm-setup.md](docs/lhm-setup.md).
- GPU NVIDIA + `nvidia-smi` di PATH untuk daya GPU asli (tanpa itu GPU = 0).

## Pakai

Double-click `PC-Power-Monitor-0.5.2.exe` (portable, tidak perlu install). Kalau upgrade dari versi lama, keluar dulu dari app lama sebelum menjalankan v0.5.2.

Kalau status masih `Estimasi · LHM tidak terdeteksi`, klik tombol di kotak peringatan struk (`Pasang LHM` kalau belum terpasang, `Nyalakan LHM` kalau sudah ada) lalu setujui prompt admin Windows. LHM dipasang di `C:\Tools\LibreHardwareMonitor` dan otomatis jalan tiap login.

## Development

```bash
cargo test                # test unit (calc, store, sensors, lhm, update)
cargo build               # debug: target/debug/pc-power-monitor.exe
cargo build --release     # exe portable: target/release/pc-power-monitor.exe
```

Semua UI ada di `src/` (Rust, iced): `app.rs` (state + view + update), `ui/theme.rs` (token warna/font Struk Token PLN), `ui/chart.rs` (grafik canvas), `ui/mod.rs` (scallop/garis putus/dotted leader), `calc.rs`, `store.rs`, `sensors.rs`, `lhm.rs`, `update.rs`, `platform.rs`. Token desain: [DESIGN.md](DESIGN.md).

## Data

Disimpan di `%APPDATA%\pc-power-monitor\` (sama dengan versi lama, history lama tetap terbaca):
- `history.jsonl` — satu baris `{t, w, cpu, gpu}` per sampel 2 detik.
- `config.json` — tarif, baseline, TDP, sumber, watt manual.

## Cara hitung

- Daya total = `cpuW + gpuW + baselineW` (atau watt manual).
- Energi tiap sampel: `w × dt / 3.6e9` kWh (`dt` = selisih waktu aktual ke sampel sebelumnya; jeda > 10 detik dihitung 0).
- Biaya = total kWh × tarif.
- `Rp/jam` dan `Rp/hari` di layar = proyeksi dari daya saat ini, bukan tagihan aktual.

## Pemakaian resource

Diukur 2026-12-30 di i5-10400F (12 thread), 24 GB RAM, Windows 11, app jalan di background (sampel 2 detik, sumber `Sensor (LHM)`):

| Versi | CPU (% total) | CPU (% 1 core) | RAM (private) | RAM (working set) | Exe |
|---|---:|---:|---:|---:|---:|
| 0.5.2 native (iced, 1 proses) | 0,25% | 2,97% | ~234 MB | ~154 MB | 8,1 MB |
| 0.3.0 Tauri (main + 6 proses WebView2) | 0,10% | 1,25% | ~232 MB | ~378 MB | 9,4 MB |
| 0.2.0 Electron (5 proses) — historis | 0,05–0,2% | 0,6–2,3% | ~276 MB | ~920 MB | 89,5 MB |

- Tanpa WebView2: tidak ada runtime browser yang ikut jalan. RAM private kira-kira setara Tauri (buffer render GPU iced/wgpu ikut terhitung); working set ~59% lebih kecil dan exe lebih kecil. Saat jendela disembunyikan ke tray: CPU ~0,16% total.
- LHM lebih berat dari app-nya sendiri kalau membaca semua sensor; untuk hemat, batasi ke CPU Package (lihat [docs/lhm-setup.md](docs/lhm-setup.md) langkah 7).
- Disk: `history.jsonl` ~51 byte/sampel → ~2,1 MB/hari (sampel 2 detik nonstop) → maksimal ~190 MB setelah retensi 90 hari.
- App tidak menyimpan data di luar `%APPDATA%\pc-power-monitor\`.

## Batasan

- Angka CPU/komponen adalah estimasi (kecuali CPU Package dari LHM); akurasi dinding asli butuh smart plug (mis. Shelly Plus Plug S).
- Waktu saat app mati/sleep tidak dihitung.

## Lisensi

MIT — lihat [LICENSE](LICENSE).
