# PC Power Monitor (Desktop App) — Design

## Intent & why
Aplikasi desktop Windows pribadi untuk memantau konsumsi daya PC (i5-10400F + GTX 1070): lihat watt realtime, grafik kapan tinggi/rendah, summary biaya listrik, dan history harian. Project terpisah dari website kalkulator listrik.

## Goals
- Baca daya realtime tiap 2 detik, tampil di jendela + tray.
- Grafik daya 24 jam (dan 7 hari) yang menunjukkan jam tinggi/rendah.
- Summary: kWh & Rp hari ini, bulan ini, rata-rata, puncak (watt + jam), terendah.
- History harian tersimpan lokal, bisa dilihat per hari.
- Sumber daya bisa diganti: sensor otomatis atau input manual (mis. hasil Taffware/Shelly).

## Non-goals
- Integrasi Shelly langsung (HTTP API) — disiapkan di desain, tidak dibangun sekarang.
- Dukungan GPU non-NVIDIA / multi-PC / cloud sync / autostart Windows.
- Akurasi kalibrasi listrik (estimasi ±10–20% sampai Shelly dipakai).

## Constraints
- Windows 10/11, Node 24 (sudah ada), Electron. Tanpa dependency selain `electron` (chart canvas custom, history JSONL, test pakai `node --test`).
- GPU: `nvidia-smi --query-gpu=power.draw --format=csv,noheader,nounits`.
- CPU: coba WMI LibreHardwareMonitor (`root\LibreHardwareMonitor`, `Sensor` dengan `SensorType='Power'` dan `Name='CPU Package'`) via PowerShell; gagal/tidak ada → estimasi `load% * TDP` (TDP default 65W, load dari delta `os.cpus()`).
- Baseline komponen lain (mobo/RAM/SSD/fan + losses PSU): konstanta editable, default 50W.
- Total = cpuW + gpuW + baselineW (atau watt manual kalau source=manual).
- Tarif default Rp 1.444,70/kWh; preset PLN: 450VA subsidi 415, 900VA subsidi 605, 900VA RTM 1.352, 1300–2200VA 1.444,70, 3500VA+ 1.699,53; editable.
- Data & config di `%APPDATA%\pc-power-monitor\`: `history.jsonl` (satu baris `{t, w, cpu, gpu}` per sampel, retensi 90 hari), `config.json`.
- Gaya UI: Swiss/International sama dengan website (`#F2EFE8`, `#111111`, `#E30613` untuk display, `#C00511` untuk teks kecil, hairline `#C9C5BC`, tanpa shadow/rounded, spacing 8px).
- Electron security: `contextIsolation: true`, `nodeIntegration: false`, preload `contextBridge`; validasi semua input angka di main process.

## Approaches (picked)
1. **Electron + JS** — dipilih. Stack sama dengan user, UI Swiss reusable, tray + window native, tanpa dependency berat lain.
2. Python + PySide6 + pyqtgraph — native, tapi beda stack, styling ribet.
3. Tauri — exe kecil, tapi butuh install Rust + VS Build Tools.
4. Local dashboard browser — paling ringan, tapi bukan app desktop (tanpa tray).

## Design (user-approved approach)

### Struktur
```
pc-power-monitor/
  package.json          # electron, scripts: start, test
  main.js               # Electron main: window, tray, poll loop, IPC, storage
  preload.js            # contextBridge: onSample, getConfig, setConfig, getSummary, getHistory, getSeries
  src/
    calc.js             # logika murni (UMD: browser/Node): estimate, cost, aggregate, series
    sensors.js          # nvidia-smi, LHM WMI, os.cpus() load → { cpuW, gpuW, source }
    store.js            # JSONL append, prune 90 hari, baca history, config.json
  renderer/
    index.html          # markup + CSS Swiss (inline style)
    renderer.js         # tampilan live, chart canvas, summary, history, settings
  test/
    calc.test.js        # node --test
    store.test.js       # node --test (pakai folder temp)
```

### Sampling
- Loop tiap 2 detik di main process: `sensors.sample()` → `{ w, cpu, gpu, source }`; append ke `history.jsonl`; kirim ke renderer via `webContents.send('sample', ...)`; update tray tooltip `PC: 245 W`.
- Sensor GPU di-cache: kalau `nvidia-smi` tidak ada → gpuW = 0, source tetap jalan.
- LHM dicek sekali saat start (apakah WMI namespace ada + sensor CPU Package ada). Kalau tidak → mode estimasi CPU. Ditampilkan di UI: `Sumber: Sensor` / `Estimasi (LHM tidak terdeteksi)` / `Manual 250 W`.

### UI (satu window 1100×760, gaya Swiss)
- Header meta + rule: judul `PC POWER` + status live (titik merah berdenyut halus, CSS) + sumber.
- **Live**: angka watt besar (64px) + `Rp/jam` + estimasi `Rp/hari` (24 jam) di kanan; strip hairline.
- **Grafik**: canvas selebar kolom; toggle `24 JAM` / `7 HARI`; sumbu Y watt dengan label min/max/avg; garis merah; area arsir tipis; hover → tooltip waktu + watt. Data 24 jam = sampel 2s (di-downsample ke lebar canvas), 7 hari = rata-rata per jam. Garis diputus saat jeda sampel > 30 detik (24 jam) atau bucket kosong (7 hari) — jeda app mati/sleep tidak disambung.
- **Summary**: grid 12 kolom, baris hairline: kWh hari ini, Rp hari ini, kWh bulan ini, Rp bulan ini, rata-rata W (hari ini), puncak (W + jam, hari ini), terendah (W + jam, hari ini).
- **History**: tabel per hari (tanggal, kWh, Rp, avg W, puncak W), terbaru di atas, maks 30 baris.
- **Settings** (panel di bawah, form): tarif Rp/kWh + preset golongan, baseline W, TDP CPU, sumber `Auto` / `Manual` + input watt manual. Tombol `Simpan`; validasi error inline. Tombol `Reset history` (konfirmasi dulu) mengosongkan `history.jsonl` + memori; config tetap.

### Aturan hitung
- `wattTotal = source === 'manual' ? manualW : cpuW + gpuW + baselineW`
- `kwh = Σ(w_i * dt_i) / 3.6e9` (watt × milidetik / 3,6 miliar = 1 kWh), `dt_i` = selisih waktu aktual ke sampel sebelumnya; kalau `dt > 10.000 ms` (sleep/app tutup) maka `dt = 0` (tidak dihitung). Sampel pertama `dt = 0`.
- `biaya = kwh * tarif` (tarif yang berlaku saat agregasi dihitung, bukan disimpan per sampel).
- Agregasi harian pakai tanggal lokal; bulan = tanggal lokal bulan berjalan.
- Rata-rata / puncak / terendah = sampel hari ini (tanggal lokal); puncak/terendah menyimpan timestamp lokal.
- Baris manual: `cpu` dan `gpu` disimpan `null`, `w` = watt manual.

### Builder calls (diputuskan)
- Validasi config: tarif > 0, baseline 0–1000W, TDP 1–500W, manualW 0–5000W; di luar itu → tolak dengan pesan error.
- LHM dicek sekali saat start; kalau namespace ada tapi `nvidia-smi` tidak ada → gpuW = 0, label tetap sesuai sumber CPU.
- Tray icon dibuat via `nativeImage.createFromDataURL` (tanpa file aset).
- IPC: `getSummary()` → `{ today, month, todayStats: { avgW, maxW, maxAt, minW, minAt } }`; `getSeries(range)` dengan `range` `'24h' | '7d'` → array `{ t, w }`; `getHistory()` → array `{ date, kwh, cost, avgW, maxW }` (maks 30, terbaru dulu).
- Format angka/tanggal `id-ID`; jam kosong di grafik 7 hari = `null` (tidak digambar).

### A11y & UX
- Label eksplisit, `aria-live="polite"` untuk angka live (dibatasi tiap 2s), focus visible, kontras ≥ 4.5:1.
- Tutup window → sembunyi ke tray; Quit dari menu tray.

## Left to builder
- Detail copy, urutan task TDD, nama fungsi final.
- Packaging exe (electron-builder) — di luar scope awal; jalankan via `npm start`.
