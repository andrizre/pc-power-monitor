# Changelog

Semua perubahan penting project ini dicatat di file ini.

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/), versi mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## [0.2.0] - 2026-12-30

### Changed
- UI dirapikan: header brand + versi, status pill (`Live · Sensor (LHM)` / `Estimasi · LHM tidak terdeteksi`), hero watt dengan rincian `CPU + GPU + Baseline`, label proyeksi biaya per jam/hari, section heading netral, grid ringkasan & form 4 kolom (2 kolom di jendela sempit), select PLN dengan chevron kustom, pesan simpan/error terpisah (aria-invalid + `role="status"`), scrollbar & selection mengikuti palet, menu aplikasi Electron dihapus.
- Input angka pakai format desimal koma Indonesia (`1444,7`), bukan titik.
- Grafik: state kosong berupa pesan, label sumbu dirapatkan di jendela sempit.

## [0.1.0] - 2026-12-29

### Added
- Monitoring daya PC realtime tiap 2 detik (CPU via LibreHardwareMonitor web server JSON, GPU via `nvidia-smi`, baseline komponen, sumber manual).
- Grafik daya 24 jam dan 7 hari (bucket per jam).
- Summary: kWh/Rp hari ini dan bulan ini, rata-rata, puncak, terendah.
- History harian (JSONL, retensi 90 hari) + tombol reset history.
- Pengaturan tarif PLN (preset 450 VA subsidi, 900 VA subsidi, 900 VA RTM, 1300–2200 VA, 3500 VA+), baseline, TDP, sumber Auto/Manual.
- Tray icon, jalan di background, opsi mulai otomatis saat Windows nyala.
- Build portable exe (`electron-builder`) dengan icon aplikasi.

### Fixed
- Konversi W·ms ke kWh pakai divisor `3.6e9` (sebelumnya 1000x terlalu tinggi).
- Grafik tidak lagi menyambung garis antar jeda sampel panjang.
- Preset tarif PLN: 1300 VA dan 2200 VA sama-sama Rp 1.444,70.
