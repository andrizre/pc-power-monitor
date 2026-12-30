# Tombol Pasang / Nyalakan LHM di app

Tanggal: 2026-12-30 · Status: menunggu approval · Target: v0.4.0

## Kenapa

Saat LHM mati atau belum terpasang, app menampilkan `Estimasi · LHM tidak terdeteksi` tanpa cara memperbaiki dari dalam app. LHM juga tidak otomatis jalan saat login (scheduled task `LibreHardwareMonitor` ada tapi belum pernah aktif), jadi tiap reboot status balik ke estimasi.

## Tujuan

- Satu tombol di app untuk memasang LHM (kalau belum ada) atau menyalakannya (kalau sudah ada), tanpa buka panduan manual.
- Setelah tombol berhasil: LHM jalan, web server port 8085 aktif, autostart elevated terdaftar, status app jadi `Live · Sensor (LHM)` dalam ≤ 2 detik tanpa restart app.
- Error jelas di UI (UAC dibatalkan, download gagal, dll).

## Non-tujuan

- Tidak membaca watt CPU tanpa LHM (tetap butuh LHM/driver MSR).
- Tidak mengubah data/history/config app.
- Tidak auto-update LHM kalau sudah terpasang.

## Pendekatan

1. **Tombol adaptif + script elevated dari Rust (dipilih)** — label `Pasang LHM` / `Nyalakan LHM`; Rust menjalankan script PowerShell elevated lewat UAC; script download/extract/config/autostart/start.
2. Tombol buka panduan/download di browser — aman tapi tetap manual dan autostart tidak beres. Ditolak karena tidak menyelesaikan masalah reboot.

## Desain

### UI

Bar tipis di bawah header, hanya muncul saat `source !== 'manual'` dan `lhm === false`:

```
┌──────────────────────────────────────────────────────────────┐
│ LHM belum aktif — watt CPU masih estimasi.   [ Pasang LHM ] │
└──────────────────────────────────────────────────────────────┘
```

- Tombol `Pasang LHM` kalau `C:\Tools\LibreHardwareMonitor\LibreHardwareMonitor.exe` belum ada; `Nyalakan LHM` kalau sudah ada.
- Saat diklik: tombol disabled, teks `Memasang…` / `Menyiapkan…`; bar tetap tampil.
- Sukses: bar hilang otomatis setelah meta/sample berikutnya (`Live · Sensor (LHM)`).
- Gagal: pesan error di bar (merah), tombol aktif lagi.
- Gaya ikut palet Swiss yang ada (paper-sunk, rule, ink button); tanpa komponen baru di luar pola `.btn`.

### Backend (Rust, `src-tauri/src/main.rs`)

- `meta_get` tambah field `lhmInstalled: bool` (cek path exe).
- Command baru `lhm_setup() -> Result<(), String>` (async, kerja di `spawn_blocking`):
  - Tulis script PowerShell tetap (const di Rust, `include_str!`) ke file temp.
  - Jalankan `powershell -NoProfile -ExecutionPolicy Bypass -File <script>` dengan `Start-Process -Verb RunAs -Wait` (UAC sekali).
  - Exit code 0 = sukses; selain itu baca file hasil/error untuk pesan.
- Script (semua path & URL hardcoded, tanpa input user):
  1. Kalau exe belum ada: download `LibreHardwareMonitor.zip` v0.9.6 (butuh .NET Framework 4.7.2, sudah ada di Windows 10/11) ke temp, extract ke `C:\Tools\LibreHardwareMonitor`.
  2. Patch `LibreHardwareMonitor.config` idempotent: `runWebServerMenuItem=true`, `updateIntervalMenuItem=3` (2 detik), `minTrayMenuItem=true`, `minCloseMenuItem=true`, `startMinMenuItem=true`, kategori selain CPU (`mainboard`, `ram`, `gpu`, `hdd`, `nic`, `psu`, `battery`, `fanController`, `powerMonitor`) = `false`. Kalau file belum ada, tulis config minimal dengan key-key itu.
  3. Daftarkan scheduled task `LibreHardwareMonitor`: logon trigger, user saat ini, `HighestAvailable`, action exe LHM (`schtasks /Create /TN LibreHardwareMonitor /TR "\"C:\Tools\LibreHardwareMonitor\LibreHardwareMonitor.exe\"" /SC ONLOGON /RL HIGHEST /F`).
  4. Start LHM (kalau belum jalan).
  5. Tulis hasil ke file status temp (sukses/gagal + pesan).
- Frontend `api.js`: `setupLhm: () => invoke('lhm_setup')`.

### Edge case

- LHM sudah jalan tapi `data.json` belum siap: script selesai, poll berikutnya (≤ 2 detik) baca LHM.
- UAC dibatalkan: `Start-Process` gagal → pesan "Izin admin dibatalkan."
- Tidak ada internet / GitHub gagal: extract tidak terjadi → pesan download gagal; LHM lama (kalau ada) tidak disentuh.
- Config LHM sudah ada: key yang sama di-update, key lain dipertahankan.
- LHM sudah terpasang di path lain: tombol `Pasang LHM` tetap pasang ke `C:\Tools\LibreHardwareMonitor` (path yang dipakai app/panduan).

## Test

- Rust unit test: fungsi patch config (key di-set, key lain dipertahankan, config kosong/minimal).
- JS test: calc tidak berubah (12 test tetap lulus).
- QA manual via exe/CDP: LHM dimatikan → bar + `Nyalakan LHM` muncul → klik → UAC → status `Live · Sensor (LHM)` dan bar hilang; test pesan error (mis. batalkan UAC atau path salah); cek scheduled task + `data.json` + autostart.
- `cargo test`, `npm test`, rebuild exe portable `dist/PC Power Monitor 0.4.0.exe`, update README/CHANGELOG/panduan, commit & push.
