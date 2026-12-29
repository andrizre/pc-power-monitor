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

## Batasan

- Angka CPU/komponen adalah estimasi (kecuali CPU Package dari LHM); akurasi dinding asli butuh smart plug (mis. Shelly Plus Plug S).
- Waktu saat app mati/sleep tidak dihitung.

## Lisensi

MIT — lihat [LICENSE](LICENSE).
