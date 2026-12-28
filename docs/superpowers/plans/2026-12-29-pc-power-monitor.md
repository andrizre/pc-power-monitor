# PC Power Monitor Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aplikasi desktop Electron yang membaca daya PC realtime, menampilkan grafik 24 jam/7 hari, summary biaya listrik, dan history harian.

**Architecture:** Main process Electron (`main.js`) polling sensor tiap 2 detik → simpan JSONL + kirim via IPC ke renderer. Logika murni di `src/calc.js`, storage di `src/store.js`, sensor di `src/sensors.js`. Renderer HTML/CSS/JS vanilla gaya Swiss, chart canvas custom.

**Tech Stack:** Electron, Node 24 built-in `node:test`, `node:assert`, vanilla JS/CSS/canvas.

**Spec:** `docs/superpowers/specs/2026-12-29-pc-power-monitor-design.md`

## Global Constraints

- Satu-satunya dependency npm: `electron` (devDependency).
- Data di `%APPDATA%\pc-power-monitor\` (`history.jsonl`, `config.json`); tests pakai folder temp, jangan sentuh data asli.
- Windows; GPU `nvidia-smi --query-gpu=power.draw --format=csv,noheader,nounits`; CPU LHM WMI `root\LibreHardwareMonitor`, fallback `os.cpus()` load × TDP 65W; baseline 50W.
- Tarif default `1444.7`; preset PLN `1352`, `1444.7`, `1699.53`.
- Total = manual ? manualW : cpuW + gpuW + baselineW. `kwh = Σ(w * dt)/3.6e6`, dt aktual cap 10.000 ms, sampel pertama dt 0.
- Summary stats = hari ini (tanggal lokal). Retensi history 90 hari.
- UI Swiss: `#F2EFE8`, `#111111`, `#E30613` (display), `#C00511` (teks kecil), hairline `#C9C5BC`, tanpa shadow/rounded, spacing 8px grid.
- Electron: `contextIsolation: true`, `nodeIntegration: false`, preload `contextBridge`. Semua input angka divalidasi di main process.
- Kontras teks ≥ 4.5:1, label eksplisit, focus visible, `aria-live` untuk angka live.

## Review Focus

- `history.jsonl` korup/terpotong (baris terakhir tak lengkap) → dibaca sebisa mungkin, tidak crash.
- File data belum ada / kosong → summary nol, grafik kosong, app tetap jalan.
- `nvidia-smi`/PowerShell tidak ada atau error/timeout → app tetap jalan dengan cpuW estimasi, gpuW 0.
- Config tidak valid / field kosong / negatif / di luar batas → tolak, kembalikan nilai lama, error inline.
- Gap waktu panjang antar sampel (sleep/app mati) → kWh tidak menggelembung (cap 10 detik).
- Renderer menerima sampel sebelum DOM siap / beruntun cepat → tidak error, tampilan tetap update.

---

### Task 1: Logika murni `src/calc.js` + test

**Files:**
- Create: `src/calc.js`, `test/calc.test.js`

**Interfaces (module.exports):**
- `MAX_DT_MS = 10000`
- `totalWatts({ source, manualW, cpuW, gpuW, baselineW }) -> number`
- `kwhFromSamples(samples) -> number` — `samples: [{t, w}]` urut waktu; dt aktual antar sampel, cap `MAX_DT_MS`, sampel pertama dt 0.
- `summarize(samples, tariff, now = Date.now()) -> { today: {kwh, cost}, month: {kwh, cost}, todayStats: {avgW, maxW, maxAt, minW, minAt} }` — tanggal lokal dari `new Date(t)`; `todayStats` hanya sampel hari ini; hari tanpa sampel → semua 0/null.
- `historyByDay(samples, tariff, limit = 30) -> [{date, kwh, cost, avgW, maxW}]` — terbaru dulu; `date` `YYYY-MM-DD` lokal.
- `series24h(samples, now) -> [{t, w}]` — hanya sampel 24 jam terakhir.
- `series7d(samples, now) -> [{t, w}|{t, w: null}]` — 168 bucket per jam lokal (awal jam), rata-rata watt, bucket kosong `w: null`.
- `formatNumber(n, digits = 0) -> string`, `formatRupiah(n) -> string` (id-ID).

- [ ] **Step 1: Tulis test gagal** `test/calc.test.js` dengan `node:test`:
  - `totalWatts` auto = 300 + 65 + 40 + 50; manual = 250.
  - `kwhFromSamples([{t:0,w:100},{t:2000,w:100},{t:4000,w:100}])` = `100*2000*2/3.6e6`.
  - gap: `[{t:0,w:100},{t:60000,w:100}]` = `100*10000/3.6e6` (cap).
  - `summarize`: sampel 2 hari (kemarin + hari ini), tarif 1444.7 → `today.kwh`, `month.kwh` (kalau bulan sama), `todayStats.avgW/maxW/maxAt/minW/minAt` hanya hari ini.
  - `historyByDay`: 2 hari, urut terbaru dulu, `avgW`/`maxW` benar.
  - `series7d`: panjang 168, bucket kosong `w: null`, bucket berisi = rata-rata.
  - `series24h`: buang sampel > 24 jam lalu.
  - `formatRupiah(104018.4)` = `Rp 104.018,40`; `formatNumber(72)` = `72`.
  - Input `NaN`/negatif di `totalWatts` → `{error}` string.
- [ ] **Step 2: Run** `node --test test/calc.test.js` → FAIL (module belum ada).
- [ ] **Step 3: Implement `src/calc.js`** (UMD: `module.exports` di Node, `window.Calc` di browser).
- [ ] **Step 4: Run** `node --test test/calc.test.js` → PASS semua.
- [ ] **Step 5: Commit** `git add src/calc.js test/calc.test.js && git commit -m "add calc logic for power, kwh, summary, series"`

---

### Task 2: Storage `src/store.js` + test

**Files:**
- Create: `src/store.js`, `test/store.test.js`

**Interfaces:**
- `validateConfig(cfg) -> {error} | normalized` — `tariff > 0`, `baselineW` 0–1000, `tdpW` 1–500, `manualW` 0–5000, `source` `'auto'|'manual'`; angka harus finite.
- `DEFAULT_CONFIG = { tariff: 1444.7, baselineW: 50, tdpW: 65, source: 'auto', manualW: 200 }`
- `createStore(dir)` → `{ appendSample({t,w,cpu,gpu}), readSamples(), pruneOlderThan(days, now), loadConfig(), saveConfig(cfg) }` — `loadConfig` merge default + ignore field invalid; `readSamples` abaikan baris JSON rusak; `saveConfig` validasi dulu, throw kalau invalid.

- [ ] **Step 1: Test gagal** `test/store.test.js` pakai `fs.mkdtempSync(os.tmpdir())`: append + read balik; baris korup di tengah/akhir diabaikan; prune buang sampel > 90 hari; config default saat file belum ada; saveConfig invalid throw; save+load roundtrip.
- [ ] **Step 2: Run** `node --test test/store.test.js` → FAIL.
- [ ] **Step 3: Implement `src/store.js`** (`fs.appendFileSync`, `fs.mkdirSync(recursive)`).
- [ ] **Step 4: Run** `node --test test/store.test.js` → PASS.
- [ ] **Step 5: Commit** `git add src/store.js test/store.test.js && git commit -m "add jsonl history store and config validation"`

---

### Task 3: Sensor `src/sensors.js`

**Files:**
- Create: `src/sensors.js`, `test/sensors.test.js`

**Interfaces:**
- `parseNvidiaSmi(stdout) -> number | null` (baris pertama, parse float, `[N/A]`/kosong → null)
- `parseLhmPower(stdout) -> number | null`
- `cpuLoad(prevCpus, curCpus) -> 0..1`
- `estimateCpuW(load, tdpW) -> number` (`load * tdpW`)
- `createSensors({ tdpW })` → `{ async init(), async sample() -> { cpuW, gpuW, lhm: boolean } }`
  - `init()`: cek sekali apakah LHM WMI namespace + sensor `CPU Package` ada (PowerShell).
  - `sample()`: GPU via `execFile('nvidia-smi', [...])` timeout 1500ms; CPU: LHM kalau ada (PowerShell timeout 2500ms), fallback `load * tdpW` dari delta `os.cpus()`; semua error → null/0, tidak throw.

- [ ] **Step 1: Test gagal** `test/sensors.test.js`: parser cases (`"39.27\n"` → 39.27, `"[N/A]"` → null, `""` → null, LHM `"123.45"` → 123.45, `cpuLoad` 50% delta → 0.5, `estimateCpuW(0.5, 65)` → 32.5).
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement `src/sensors.js`.**
- [ ] **Step 4: Run** → PASS. Lalu cek manual sekali: `node -e "const s=require('./src/sensors.js').createSensors({tdpW:65}); (async()=>{await s.init(); console.log(await s.sample(), await s.sample())})()"` → gpuW ≈ 30–60 saat idle.
- [ ] **Step 5: Commit** `git add src/sensors.js test/sensors.test.js && git commit -m "add gpu/cpu sensor readers with fallback"`

---

### Task 4: Electron main + preload + package.json

**Files:**
- Create: `package.json`, `main.js`, `preload.js`

**Interfaces:**
- `preload.js` exposes `window.api`: `onSample(cb)`, `getInitial()` → `{ config, samples, summary, history, series24h, series7d }` (atau dipisah: `getConfig()`, `getSummary()`, `getHistory()`, `getSeries(range)` — pakai yang dipisah), `saveConfig(cfg)` → `{ok}|{error}`, `setRange(range)` tidak perlu (renderer panggil `getSeries`).
- Main menyimpan samples di memori (load saat start, append tiap sampel) + tulis JSONL; prune > 90 hari saat start.

- [ ] **Step 1:** `package.json`: `name pc-power-monitor`, `main main.js`, `scripts: { start: "electron .", test: "node --test test/" }`, devDependency `electron` (`npm i -D electron`).
- [ ] **Step 2:** `main.js`: single instance lock; `BrowserWindow` 1100×760, `webPreferences: { preload, contextIsolation: true, nodeIntegration: false }`; `Tray` dengan `nativeImage.createFromDataURL` ikon 16×16 kotak hitam + huruf `W`; klik tray → show; close → hide ke tray (kecuali `app.isQuitting`); menu tray Show/Quit.
- [ ] **Step 3:** Loop `setInterval(2000)`: `sensors.sample()` → hitung watt (config source) → sample `{t, w, cpu, gpu}` (manual: cpu/gpu null) → `store.appendSample` → push memori → `win.webContents.send('sample', sample)`; update tray tooltip `PC: <w> W`.
- [ ] **Step 4:** IPC handlers `config:get`, `config:save` (validasi store; invalid → `{error}`), `summary:get`, `history:get`, `series:get`.
- [ ] **Step 5:** Smoke check `npm start` → window muncul, log sample tiap 2 detik di console. Commit `git add package.json main.js preload.js && git commit -m "add electron main process, tray, ipc"`.

---

### Task 5: Renderer Swiss UI

**Files:**
- Create: `renderer/index.html` (CSS inline), `renderer/renderer.js`

**Interfaces:** consumes `window.api` dari Task 4; DOM ids bebas dipilih, dipakai konsisten di `renderer.js`.

- [ ] **Step 1:** `index.html` gaya Swiss (tokens sama dengan website: paper/ink/red/rule, 12-col grid, hairline, angka `tabular-nums`, tanpa rounded/shadow):
  - Header: `PC POWER` + status live + label sumber (`Sensor` / `Estimasi (LHM tidak terdeteksi)` / `Manual <w> W`).
  - Live: watt besar + `Rp/jam` + `Rp/hari`.
  - Chart: `<canvas>` + toggle `24 JAM` / `7 HARI`; hover tooltip (waktu + watt); sumbu Y label min/max.
  - Summary: kWh/Rp hari ini, kWh/Rp bulan ini, rata-rata, puncak (W + jam), terendah (W + jam) — hari ini.
  - History: tabel tanggal, kWh, Rp, avg W, puncak W (maks 30, terbaru dulu).
  - Settings: tarif + preset PLN, baseline W, TDP, source Auto/Manual + manualW, tombol Simpan, error inline.
- [ ] **Step 2:** `renderer.js`: init fetch config+summary+history+series; `api.onSample` update live & re-render summary/chart berkala (chart max tiap 2s); canvas chart dengan DPR scaling, garis merah, grid hairline, bucket null dilewati; resize handler; settings submit → `api.saveConfig` → error inline atau update label sumber; format `id-ID` via `Calc`.
- [ ] **Step 3:** `npm start` QA manual: angka live update; chart 24 jam & 7 hari; hover tooltip; summary masuk akal; history muncul setelah ada data; ubah tarif → Rp berubah; source Manual 250W → watt = 250; input tarif 0 → error inline. Cek kontras & keyboard focus.
- [ ] **Step 4:** Commit `git add renderer && git commit -m "add swiss-style renderer with live watt, chart, summary, history, settings"`.

---

### Task 6: Final checks

- [ ] `npm test` → semua test pass (calc, store, sensors).
- [ ] `npm start` sekali lagi, pastikan `%APPDATA%\pc-power-monitor\history.jsonl` terisi dan config tersimpan setelah restart.
- [ ] Commit sisa perubahan bila ada; merge branch ke `master` setelah approval user.
