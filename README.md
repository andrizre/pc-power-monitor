# PC Power Monitor

Aplikasi desktop Windows (Electron) untuk memantau konsumsi daya PC secara realtime, lengkap dengan grafik, summary biaya listrik, dan history harian.

## Fitur

- Daya realtime tiap 2 detik: CPU package power (LibreHardwareMonitor), GPU power (`nvidia-smi`), baseline komponen lain.
- Grafik daya 24 jam dan 7 hari (rata-rata per jam); garis putus saat app mati/sleep.
- Summary: kWh & Rp hari ini, kWh & Rp bulan ini, rata-rata, puncak, terendah.
- History harian (retensi 90 hari) + tombol reset.
- Pengaturan: tarif PLN (preset 450/900/1300-2200/3500 VA), baseline, TDP, sumber Auto/Manual.
- Tray icon, mulai otomatis saat Windows nyala (opsional, tersembunyi di tray).

## Prasyarat

- Windows 10/11 x64.
- [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases) jalan sebagai admin dengan **Options → Remote Web Server → Run** (port 8085) untuk membaca CPU package power. Tanpa ini, CPU diestimasi dari beban × TDP.
- GPU NVIDIA + `nvidia-smi` di PATH untuk daya GPU asli (tanpa itu GPU = 0).

## Pakai

Double-click `dist/PC Power Monitor 0.1.0.exe` (portable, tidak perlu install).

## Development

```bash
npm install
npm start      # jalankan app
npm test       # test logika (node --test)
npx electron-builder --win portable   # build exe
```

## Data

Disimpan di `%APPDATA%\pc-power-monitor\`:
- `history.jsonl` — satu baris `{t, w, cpu, gpu}` per sampel 2 detik.
- `config.json` — tarif, baseline, TDP, sumber, watt manual.

## Cara hitung

- Daya total = `cpuW + gpuW + baselineW` (atau watt manual).
- Energi tiap sampel: `w × dt / 3.6e9` kWh (`dt` = selisih waktu aktual ke sampel sebelumnya; jeda > 10 detik dihitung 0).
- Biaya = total kWh × tarif.
- `Rp/jam` dan `Rp/hari` di layar = proyeksi dari daya saat ini, bukan tagihan aktual.

## Pemakaian resource

Diukur 2026-12-30 di i5-10400F (12 thread), 24 GB RAM, Windows 11, app jalan di background (sampel 2 detik, sumber `Sensor (LHM)`), rata-rata 10 detik idle:

| Proses | CPU (% total) | CPU (% 1 core) | RAM (private) | RAM (working set) |
|---|---:|---:|---:|---:|
| PC Power Monitor (5 proses Electron) | 0,05–0,2% | 0,6–2,3% | ~276 MB | ~920 MB |
| LibreHardwareMonitor (default semua sensor, interval 1 detik) | 0,27–0,35% | 3–4% | ~203 MB | ~156 MB |
| LibreHardwareMonitor (hanya CPU, interval 2 detik) | 0,01% | 0,15% | ~26 MB | ~84 MB |

### Ringankan LibreHardwareMonitor

App hanya butuh `CPU Package` (watt) dari LHM — GPU sudah dari `nvidia-smi`, RAM tidak dipakai. Di menu **Options** LHM:
- Matikan semua kategori kecuali **CPU**: Motherboard, Memory, GPU, Storage, Network, PSU, Battery, Fan Controller, Power Monitor.
- **Update Interval → 2 seconds** (default 1 detik; app sampel tiap 2 detik).
- Efek terukur: RAM private 203 → 26 MB, CPU 3–4% → 0,15% (1 core), `data.json` 168 → 12,6 KB.

- Working set dijumlah antar proses bisa dobel (memori bersama dihitung per proses); private bytes lebih dekat ke RAM nyata.
- LHM lebih berat dari app-nya sendiri karena membaca semua sensor (CPU, GPU, disk, network) tiap ~1 detik. Kalau cuma butuh CPU Package, sensor lain bisa dimatikan di LHM.
- Disk: `history.jsonl` ~51 byte/sampel → ~2,1 MB/hari (sampel 2 detik nonstop) → maksimal ~190 MB setelah retensi 90 hari.
- App tidak menyimpan data di luar `%APPDATA%\pc-power-monitor\`.

## Batasan

- Angka CPU/komponen adalah estimasi (kecuali CPU Package dari LHM); akurasi dinding asli butuh smart plug (mis. Shelly Plus Plug S).
- Waktu saat app mati/sleep tidak dihitung.

## Lisensi

MIT — lihat [LICENSE](LICENSE).
