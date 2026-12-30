# Panduan pasang LibreHardwareMonitor (LHM)

LHM dipakai **hanya** untuk membaca watt CPU (`CPU Package`). GPU tetap dari `nvidia-smi`, komponen lain pakai baseline. Tanpa LHM app tetap jalan, tapi CPU diestimasi dari beban × TDP.

> **Cara cepat:** app versi 0.4.0+ bisa memasang dan menyalakan LHM sendiri. Saat status `Estimasi · LHM tidak terdeteksi`, klik **Pasang LHM** (belum terpasang) atau **Nyalakan LHM** (sudah ada) di kotak peringatan struk, lalu setujui prompt admin. App melakukan langkah 1–7 di bawah otomatis dan mendaftarkan autostart saat login. Panduan manual di bawah tetap berlaku kalau mau atur sendiri.

- Download: [github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases)
- Versi yang dites: **v0.9.6** ([`LibreHardwareMonitor.NET.10.zip`](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/download/v0.9.6/LibreHardwareMonitor.NET.10.zip))

## 1. Download

Buka halaman Releases, pilih salah satu:

| File | Butuh |
|---|---|
| `LibreHardwareMonitor.zip` | .NET Framework 4.7.2 (sudah ada di Windows 10/11) |
| `LibreHardwareMonitor.NET.10.zip` | .NET 10 runtime |

## 2. Extract

Extract zip ke `C:\Tools\LibreHardwareMonitor` (jangan di `Program Files` supaya file config gampang diedit). Isinya portable, tidak ada installer.

## 3. Jalankan sebagai Administrator

Klik kanan `LibreHardwareMonitor.exe` → **Run as administrator** → **Yes**.

Wajib admin: watt `CPU Package` di Intel dibaca lewat MSR (kernel driver). Tanpa admin, `Powers` cuma menampilkan `CPU Cores` dan `CPU Package` tidak muncul.

## 4. Pastikan CPU Package kebaca

Expand `PC → CPU → Powers`. Harus ada baris **CPU Package** dengan nilai watt (contoh 43,1 W):

![LHM Powers: CPU Package](images/lhm-package.png)

Kalau tidak ada, cek langkah 3 (belum jalan sebagai admin).

## 5. Nyalakan Remote Web Server

1. Klik menu **Options → Remote Web Server**.
2. Centang **Run**.
3. Biarkan **Interface** default (`localhost`) dan **Port** `8085`.

![Menu Options → Remote Web Server](images/lhm-menu.png)

Cek di browser: buka `http://127.0.0.1:8085/data.json`. Cari `"Text": "CPU Package"` dengan `"Value"` berisi watt (mis. `"43.1 W"`). Kalau halaman terbuka, server sudah benar.

## 6. Otomatis saat Windows nyala

Di menu **Options**, centang:

- **Run On Windows Startup** — LHM jalan otomatis (lewat scheduled task, tetap elevated).
- **Minimize To Tray** dan **Minimize On Close** — jangan tampilkan jendela LHM tiap login.

## 7. Opsional: bikin LHM ringan

App cuma butuh `CPU Package`; sensor lain hanya buang RAM/CPU. Di LHM:

- **Options → Update Interval → 2 seconds** (app sampel tiap 2 detik).
- Matikan kategori selain CPU: Motherboard, Memory, GPU, Storage, Network, PSU, Battery, Fan Controller, Power Monitor.

Kalau menu kategori tidak ada di versi LHM kamu, tutup LHM lalu edit `C:\Tools\LibreHardwareMonitor\LibreHardwareMonitor.config` — set key berikut ke `false` (sisakan `cpuMenuItem`), lalu jalankan lagi LHM:

```xml
<add key="mainboardMenuItem" value="false" />
<add key="ramMenuItem" value="false" />
<add key="gpuMenuItem" value="false" />
<add key="hddMenuItem" value="false" />
<add key="nicMenuItem" value="false" />
<add key="psuMenuItem" value="false" />
<add key="batteryMenuItem" value="false" />
<add key="fanControllerMenuItem" value="false" />
<add key="powerMonitorMenuItem" value="false" />
<add key="updateIntervalMenuItem" value="3" />
```

Efek terukur: RAM private LHM 203 → 26 MB, CPU 3–4% → 0,15% (1 core), `data.json` 168 → 12,6 KB.

## 8. Cek di PC Power Monitor

Buka app. Status kanan atas harus **Live · Sensor (LHM)** dan rincian menampilkan `CPU xx,x W` asli:

![App dengan sensor LHM](images/app-lhm-live.png)

Kalau statusnya **Estimasi · LHM tidak terdeteksi**:

1. Pastikan LHM masih jalan (ikon tray) dan sudah admin.
2. Buka `http://127.0.0.1:8085/data.json` di browser — harus muncul JSON.
3. Pastikan ada node `"Text": "CPU Package"`.
4. Tunggu satu siklus sampel (2 detik); app cek LHM tiap sampel, tidak perlu restart.
