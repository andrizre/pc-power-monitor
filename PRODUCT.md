# Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

## Stack

Rust + iced (native GUI, tanpa WebView). Windows dulu; sensor disiapkan untuk Linux.

## Users

Pemilik PC Windows (pribadi dan komunitas tech/DIY Indonesia) yang penasaran berapa watt dan berapa rupiah listrik yang dipakai PC-nya, dipakai di rumah sambil bekerja atau main. Mereka membuka app sebentar untuk lihat angka sekarang dan biaya hari/bulan ini, lalu membiarkannya jalan di tray.

## Product Purpose

Monitor daya PC realtime yang langsung mengubah watt jadi kWh dan rupiah sesuai tarif PLN. Sukses = user bisa jawab "PC saya makan berapa watt dan berapa rupiah hari ini" dalam beberapa detik, tanpa setup ribet.

## Positioning

Pilihan simpel dan lokal: satu exe portable, UI Indonesia, preset tarif PLN, MIT, dan akurasi sudah diuji vs alat ukur stopkontak (selisih ~1–10 W). Bukan pesaing fitur WattSeal (tanpa per-app, MQTT, atau lintas platform).

## Operating Context

Dipakai di desktop Windows 10/11, biasanya berjalan di background dengan tray icon dan autostart opsional. Data lokal di `%APPDATA%\pc-power-monitor\` (`config.json`, `history.jsonl`). Sumber watt: LibreHardwareMonitor web server port 8085 (CPU Package), `nvidia-smi` (GPU), baseline komponen, estimasi beban × TDP kalau LHM tidak ada, atau watt manual.

## Capabilities and Constraints

- Live watt tiap 2 detik, breakdown CPU/GPU/baseline, proyeksi Rp/jam & Rp/hari.
- Grafik 24 jam dan 7 hari, ringkasan hari/bulan ini + rata-rata/puncak, history harian 90 hari + reset.
- Pengaturan: tarif + preset PLN (450/900/1300–2200/3500 VA), baseline, TDP, sumber Auto/Manual, watt manual, autostart.
- Tombol Pasang/Nyalakan LHM (UAC sekali, download/extract/config/autostart/start).
- Tray: klik kiri toggle window, tooltip watt live, menu Tampilkan/Keluar; close menyembunyikan ke tray; single instance; `--autostart` mulai tersembunyi.
- Versi native: tanpa HTML/JS/WebView, satu binary Rust.
- Data dan format config/history v0.4.0 harus tetap terbaca.

## Brand Commitments

Nama: PC Power Monitor. Bahasa UI: Indonesia. Lisensi MIT. Tidak ada klaim berlebihan; angka estimasi ditandai jujur (`Estimasi · LHM tidak terdeteksi`).

## Evidence on Hand

Repo https://github.com/mharits197/pc-power-monitor, release v0.4.0, screenshot di `docs/images/`, panduan `docs/lhm-setup.md`, test hasil ukur vs stopkontak (catatan user, bukan lab).

## Product Principles

- Angka penting dulu: watt dan rupiah terbaca sekilas.
- Jujur soal sumber data: live sensor vs estimasi vs manual dibedakan jelas.
- Lokal dan ringan: data di PC sendiri, satu exe, tanpa layanan luar.
- Setup semudah mungkin: LHM bisa dipasang dari dalam app.

## Accessibility & Inclusion

Teks kontras tinggi, ukuran font nyaman dibaca, status tidak hanya bergantung warna (ada label teks).
