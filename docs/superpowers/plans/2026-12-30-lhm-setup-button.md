# Tombol Pasang / Nyalakan LHM Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tombol di app untuk memasang atau menyalakan LibreHardwareMonitor (LHM) otomatis lewat UAC sekali, sehingga status berubah dari `Estimasi` ke `Live · Sensor (LHM)` tanpa restart.

**Architecture:** Rust command `lhm_setup` menulis config LHM yang sudah di-patch (fungsi murni `apply_lhm_config`) + script PowerShell tertanam (`src-tauri/lhm-setup.ps1`) ke temp, lalu menjalankan script; script self-elevate via UAC, download/extract LHM bila belum ada, copy config, daftarkan scheduled task autostart elevated, start LHM, tunggu `data.json` siap. Frontend menampilkan bar tipis + tombol adaptif berdasarkan `meta.lhm` / `meta.lhmInstalled`.

**Tech Stack:** Tauri 2, Rust (serde, ureq, windows-sys), PowerShell 5.1 (Invoke-WebRequest, Expand-Archive, schtasks), vanilla JS/CSS di `renderer/`.

**Spec:** `docs/superpowers/specs/2026-12-30-lhm-setup-button-design.md`

## Global Constraints

- Path LHM tetap: `C:\Tools\LibreHardwareMonitor\LibreHardwareMonitor.exe`; config `C:\Tools\LibreHardwareMonitor\LibreHardwareMonitor.config`.
- URL download tetap: `https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/download/v0.9.6/LibreHardwareMonitor.zip`.
- Config key LHM: `runWebServerMenuItem=true`, `updateIntervalMenuItem=3`, `minTrayMenuItem=true`, `minCloseMenuItem=true`, `startMinMenuItem=true`, `cpuMenuItem=true`, kategori lain (`mainboardMenuItem`, `ramMenuItem`, `gpuMenuItem`, `hddMenuItem`, `nicMenuItem`, `psuMenuItem`, `batteryMenuItem`, `fanControllerMenuItem`, `powerMonitorMenuItem`) = `false`.
- Scheduled task: nama `LibreHardwareMonitor`, logon trigger, user saat ini, `HighestAvailable`, action exe LHM.
- Semua path/URL hardcoded di script; tanpa input user; script ditulis ke temp dan dijalankan `-NoProfile -ExecutionPolicy Bypass`.
- UI ikut palet Swiss yang ada (`--paper-sunk`, `--ink`, `--red`, `--red-text`), tanpa dependency baru.
- Versi naik ke `0.4.0` di `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`.
- Bahasa UI Indonesia; identifier/kode English.

## Review Focus

- Config LHM yang sudah ada (banyak key plot/sensor lain) tidak boleh kehilangan key selain yang di-patch; config kosong/hilang harus menghasilkan XML valid yang tetap membuat web server + CPU-only aktif.
- LHM sudah jalan tapi web server mati (config lama): tombol `Nyalakan LHM` harus tetap membuat `data.json` hidup (restart LHM dengan config baru), bukan cuma cek proses.
- UAC dibatalkan atau download gagal: tombol kembali aktif dan pesan error tampil di bar, status tetap `Estimasi`, tidak ada file setengah terpasang yang bikin app crash.
- Klik ganda saat proses berjalan: tombol disabled, tidak ada dua proses setup/UAC.
- Mode `Manual`: bar tidak muncul walau LHM mati (LHM tidak relevan).

---

### Task 1: Config patcher LHM (Rust murni + test)

**Files:**
- Modify: `src-tauri/src/main.rs`
- Test: `src-tauri/src/main.rs` (`#[cfg(test)] mod tests`)

**Interfaces:**
- Produces: `fn apply_lhm_config(existing: &str) -> String` — kembalikan isi config LHM dengan semua key di Global Constraints di-set; key lain di `existing` dipertahankan; kalau `existing` kosong/tidak punya `<appSettings>`, hasilkan dokumen XML minimal lengkap.

- [ ] **Step 1: Tulis test gagal** di `mod tests`:

```rust
#[test]
fn apply_lhm_config_fresh_creates_minimal_xml() {
    let out = apply_lhm_config("");
    for (k, v) in [
        ("runWebServerMenuItem", "true"), ("updateIntervalMenuItem", "3"),
        ("minTrayMenuItem", "true"), ("minCloseMenuItem", "true"), ("startMinMenuItem", "true"),
        ("cpuMenuItem", "true"), ("mainboardMenuItem", "false"), ("ramMenuItem", "false"),
        ("gpuMenuItem", "false"), ("hddMenuItem", "false"), ("nicMenuItem", "false"),
        ("psuMenuItem", "false"), ("batteryMenuItem", "false"), ("fanControllerMenuItem", "false"),
        ("powerMonitorMenuItem", "false"),
    ] {
        assert!(out.contains(&format!("<add key=\"{k}\" value=\"{v}\" />")), "missing {k}={v}");
    }
    assert!(out.contains("<configuration>") && out.contains("</appSettings>"));
}

#[test]
fn apply_lhm_config_preserves_other_keys_and_updates_existing() {
    let existing = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <appSettings>\n    <add key=\"/intelcpu/0/load/0/plot\" value=\"false\" />\n    <add key=\"runWebServerMenuItem\" value=\"false\" />\n    <add key=\"updateIntervalMenuItem\" value=\"1\" />\n  </appSettings>\n</configuration>\n";
    let out = apply_lhm_config(existing);
    assert!(out.contains("<add key=\"/intelcpu/0/load/0/plot\" value=\"false\" />"));
    assert!(out.contains("<add key=\"runWebServerMenuItem\" value=\"true\" />"));
    assert!(out.contains("<add key=\"updateIntervalMenuItem\" value=\"3\" />"));
    assert!(!out.contains("<add key=\"runWebServerMenuItem\" value=\"false\" />"));
    assert_eq!(out.matches("</appSettings>").count(), 1);
    assert!(out.contains("<add key=\"cpuMenuItem\" value=\"true\" />"));
}
```

- [ ] **Step 2: Jalankan test, pastikan gagal**

Run: `cargo test --manifest-path src-tauri/Cargo.toml apply_lhm_config`
Expected: FAIL compile (`apply_lhm_config` not found).

- [ ] **Step 3: Implementasi `apply_lhm_config`** di `main.rs` dekat store:

```rust
const LHM_CONFIG_KEYS: [(&str, &str); 15] = [
    ("runWebServerMenuItem", "true"), ("updateIntervalMenuItem", "3"),
    ("minTrayMenuItem", "true"), ("minCloseMenuItem", "true"), ("startMinMenuItem", "true"),
    ("cpuMenuItem", "true"), ("mainboardMenuItem", "false"), ("ramMenuItem", "false"),
    ("gpuMenuItem", "false"), ("hddMenuItem", "false"), ("nicMenuItem", "false"),
    ("psuMenuItem", "false"), ("batteryMenuItem", "false"), ("fanControllerMenuItem", "false"),
    ("powerMonitorMenuItem", "false"),
];

fn apply_lhm_config(existing: &str) -> String {
    if !existing.contains("<appSettings>") {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <appSettings>\n");
        for (k, v) in LHM_CONFIG_KEYS { out.push_str(&format!("    <add key=\"{k}\" value=\"{v}\" />\n")); }
        out.push_str("  </appSettings>\n</configuration>\n");
        return out;
    }
    let mut lines: Vec<String> = existing.lines().map(|l| l.trim_end_matches('\r').to_string()).collect();
    let mut missing: Vec<(&str, &str)> = Vec::new();
    for (k, v) in LHM_CONFIG_KEYS {
        let needle = format!("key=\"{k}\"");
        if let Some(i) = lines.iter().position(|l| l.contains(&needle)) {
            lines[i] = format!("    <add key=\"{k}\" value=\"{v}\" />");
        } else { missing.push((k, v)); }
    }
    if !missing.is_empty() {
        if let Some(i) = lines.iter().position(|l| l.contains("</appSettings>")) {
            let insert: Vec<String> = missing.iter().map(|(k, v)| format!("    <add key=\"{k}\" value=\"{v}\" />")).collect();
            lines.splice(i..i, insert);
        }
    }
    lines.join("\n") + "\n"
}
```

- [ ] **Step 4: Jalankan test, pastikan lulus**

Run: `cargo test --manifest-path src-tauri/Cargo.toml apply_lhm_config`
Expected: PASS 2 test.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/main.rs
git commit -m "feat: LHM config patcher (CPU-only, web server, tray)"
```

---

### Task 2: Backend `lhm_setup` + script PowerShell + `meta.lhmInstalled`

**Files:**
- Create: `src-tauri/lhm-setup.ps1`
- Modify: `src-tauri/src/main.rs`

**Interfaces:**
- Consumes: `apply_lhm_config(&str) -> String` (Task 1).
- Produces: command `lhm_setup() -> Result<(), String>` (async, nama invoke `lhm_setup`); `meta_get` menambah field `lhmInstalled: bool`; helper `fn lhm_installed() -> bool`; helper `fn setup_error(result_text: &str) -> String`.

- [ ] **Step 1: Tulis test gagal** untuk `setup_error` di `mod tests`:

```rust
#[test]
fn setup_error_extracts_message() {
    assert_eq!(setup_error("ERR:Izin admin dibatalkan."), "Izin admin dibatalkan.");
    assert_eq!(setup_error("ERR:Download LHM gagal."), "Download LHM gagal.");
    assert_eq!(setup_error(""), "Pemasangan LHM gagal.");
    assert_eq!(setup_error("OK"), "Pemasangan LHM gagal.");
}
```

- [ ] **Step 2: Jalankan test, pastikan gagal**

Run: `cargo test --manifest-path src-tauri/Cargo.toml setup_error`
Expected: FAIL compile (`setup_error` not found).

- [ ] **Step 3: Buat `src-tauri/lhm-setup.ps1`**

Isi lengkap:

```powershell
param([string]$ConfigSource, [string]$ResultFile)
$ErrorActionPreference = 'Stop'

if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
  try {
    $argLine = '-NoProfile -ExecutionPolicy Bypass -File "' + $PSCommandPath + '" -ConfigSource "' + $ConfigSource + '" -ResultFile "' + $ResultFile + '"'
    $p = Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList $argLine -WindowStyle Hidden -Wait -PassThru
    exit $p.ExitCode
  } catch {
    Set-Content -Path $ResultFile -Value 'ERR:Izin admin dibatalkan.' -Encoding UTF8
    exit 1
  }
}

$dir = 'C:\Tools\LibreHardwareMonitor'
$exe = Join-Path $dir 'LibreHardwareMonitor.exe'
$cfg = Join-Path $dir 'LibreHardwareMonitor.config'
$url = 'https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/download/v0.9.6/LibreHardwareMonitor.zip'

function Fail([string]$msg) {
  Set-Content -Path $ResultFile -Value ("ERR:" + $msg) -Encoding UTF8
  exit 1
}
function WebUp {
  try {
    $r = Invoke-WebRequest -Uri 'http://127.0.0.1:8085/data.json' -UseBasicParsing -TimeoutSec 2
    return ($r.StatusCode -eq 200)
  } catch { return $false }
}

try {
  if (-not (Test-Path $exe)) {
    $zip = Join-Path $env:TEMP 'LibreHardwareMonitor.zip'
    try { Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing } catch { Fail 'Download LHM gagal. Cek koneksi internet.' }
    try { New-Item -ItemType Directory -Force -Path $dir | Out-Null } catch { Fail 'Tidak bisa membuat folder C:\Tools\LibreHardwareMonitor.' }
    try { Expand-Archive -Path $zip -DestinationPath $dir -Force } catch { Fail 'Extract LHM gagal.' }
    if (-not (Test-Path $exe)) { Fail 'File LHM tidak ditemukan setelah extract.' }
  }

  try { Copy-Item -Path $ConfigSource -Destination $cfg -Force } catch { Fail 'Gagal menulis config LHM.' }

  if (-not (WebUp)) {
    Get-Process -Name 'LibreHardwareMonitor' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
    & schtasks.exe /Create /TN LibreHardwareMonitor /TR $exe /SC ONLOGON /RL HIGHEST /F | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail 'Gagal mendaftarkan autostart LHM.' }
    Start-Process -FilePath $exe -WorkingDirectory $dir
    $ok = $false
    for ($i = 0; $i -lt 20; $i++) {
      Start-Sleep -Milliseconds 500
      if (WebUp) { $ok = $true; break }
    }
    if (-not $ok) { Fail 'LHM jalan tapi web server 8085 tidak merespons.' }
  }

  Set-Content -Path $ResultFile -Value 'OK' -Encoding UTF8
  exit 0
} catch {
  Fail ('Gagal: ' + $_.Exception.Message)
}
```

- [ ] **Step 4: Implementasi Rust** di `main.rs`:

```rust
const LHM_DIR: &str = r"C:\Tools\LibreHardwareMonitor";
const LHM_SETUP_PS1: &str = include_str!("../lhm-setup.ps1");

fn lhm_exe_path() -> PathBuf { Path::new(LHM_DIR).join("LibreHardwareMonitor.exe") }
fn lhm_installed() -> bool { lhm_exe_path().is_file() }

fn setup_error(result_text: &str) -> String {
    let t = result_text.trim();
    if t == "OK" || t.is_empty() { return "Pemasangan LHM gagal.".into(); }
    t.strip_prefix("ERR:").unwrap_or(t).to_string()
}

fn run_lhm_setup() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let tmp = std::env::temp_dir();
    let script = tmp.join("pc-power-monitor-lhm-setup.ps1");
    let cfg_src = tmp.join("pc-power-monitor-lhm.config");
    let result = tmp.join("pc-power-monitor-lhm-result.txt");
    let _ = fs::remove_file(&result);
    let existing = fs::read_to_string(Path::new(LHM_DIR).join("LibreHardwareMonitor.config")).unwrap_or_default();
    fs::write(&cfg_src, apply_lhm_config(&existing)).map_err(|e| e.to_string())?;
    fs::write(&script, LHM_SETUP_PS1).map_err(|e| e.to_string())?;
    let status = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-ConfigSource").arg(&cfg_src)
        .arg("-ResultFile").arg(&result)
        .creation_flags(0x08000000)
        .status()
        .map_err(|e| format!("Gagal menjalankan PowerShell: {e}"))?;
    if status.success() { return Ok(()); }
    Err(setup_error(&fs::read_to_string(&result).unwrap_or_default()))
}

#[tauri::command]
async fn lhm_setup() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(run_lhm_setup).await.map_err(|e| e.to_string())?
}
```

- Tambah `"lhmInstalled": lhm_installed(),` di `meta_get`, dan daftarkan `lhm_setup` di `tauri::generate_handler![...]`.

- [ ] **Step 5: Jalankan test + build cek**

Run: `cargo test --manifest-path src-tauri/Cargo.toml`
Expected: PASS semua (11 test).

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/main.rs src-tauri/lhm-setup.ps1
git commit -m "feat: lhm_setup command + elevated PowerShell installer"
```

---

### Task 3: UI bar + tombol adaptif

**Files:**
- Modify: `renderer/index.html`, `renderer/renderer.js`, `renderer/api.js`

**Interfaces:**
- Consumes: `meta.lhmInstalled` (Task 2), `window.api.setupLhm()` (Task 3 sendiri, invoke `lhm_setup`).
- Produces: elemen `#lhm-bar`, `#lhm-msg`, `#lhm-btn`; bar muncul hanya saat `source !== 'manual' && !lhm`.

- [ ] **Step 1: `renderer/api.js`** tambah `setupLhm: () => invoke('lhm_setup'),`.

- [ ] **Step 2: `renderer/index.html`**

CSS (dekat `.form-msg`):

```css
.lhm-bar { display: flex; align-items: center; justify-content: space-between; gap: var(--s2); margin-top: var(--s2); padding: 10px 12px 10px 16px; background: var(--paper-sunk); border-left: 3px solid var(--red); font-size: 14px; }
.lhm-bar p { margin: 0; }
.lhm-bar .btn { height: 34px; padding: 0 14px; font-size: 13px; }
.lhm-bar.is-error p { color: var(--red-text); }
```

Ganti `.topbar + section { border-top: 0; padding-top: var(--s4); }` jadi `.topbar + section, .lhm-bar + section { border-top: 0; padding-top: var(--s4); }`.

Markup setelah `</header>`:

```html
<div class="lhm-bar" id="lhm-bar" hidden>
  <p id="lhm-msg" role="status" aria-live="polite">LHM belum aktif — watt CPU masih estimasi.</p>
  <button type="button" class="btn primary" id="lhm-btn">Pasang LHM</button>
</div>
```

- [ ] **Step 3: `renderer/renderer.js`**

- Const `LHM_DEFAULT_MSG = 'LHM belum aktif — watt CPU masih estimasi.';` dan state `let lhmBusy = false;`.
- Di `applyStatus(meta)` setelah toggle class status:

```js
const showLhm = meta.source !== 'manual' && !meta.lhm;
$('lhm-bar').hidden = !showLhm;
if (!showLhm) {
  lhmBusy = false;
  $('lhm-bar').classList.remove('is-error');
  $('lhm-msg').textContent = LHM_DEFAULT_MSG;
  $('lhm-btn').disabled = false;
  $('lhm-btn').textContent = 'Pasang LHM';
} else if (!lhmBusy) {
  $('lhm-btn').textContent = meta.lhmInstalled ? 'Nyalakan LHM' : 'Pasang LHM';
}
```

- Handler tombol (sebelum init):

```js
$('lhm-btn').addEventListener('click', async () => {
  if (lhmBusy) return;
  lhmBusy = true;
  const btn = $('lhm-btn'), bar = $('lhm-bar'), msg = $('lhm-msg');
  const installing = btn.textContent === 'Pasang LHM';
  btn.disabled = true;
  bar.classList.remove('is-error');
  msg.textContent = (installing ? 'Memasang LHM…' : 'Menyiapkan LHM…') + ' setujui prompt admin.';
  btn.textContent = installing ? 'Memasang…' : 'Menyiapkan…';
  try {
    await window.api.setupLhm();
    msg.textContent = 'LHM aktif. Menunggu data sensor…';
    let meta = null;
    for (let i = 0; i < 10; i++) {
      await new Promise((r) => setTimeout(r, 1000));
      meta = await window.api.getMeta();
      if (meta.lhm) break;
    }
    await refreshAll();
    if (!meta || !meta.lhm) throw new Error('LHM terpasang tapi sensor belum terdeteksi. Cek panduan LHM.');
  } catch (e) {
    lhmBusy = false;
    btn.disabled = false;
    bar.classList.add('is-error');
    msg.textContent = String(e && e.message ? e.message : e);
    btn.textContent = installing ? 'Pasang LHM' : 'Nyalakan LHM';
  }
});
```

- [ ] **Step 4: Cek sintaks + test JS**

Run: `node --check renderer/renderer.js && node --check renderer/api.js && npm test`
Expected: syntax OK, 12 test PASS.

- [ ] **Step 5: Commit**

```bash
git add renderer/index.html renderer/renderer.js renderer/api.js
git commit -m "feat: bar + tombol Pasang/Nyalakan LHM di UI"
```

---

### Task 4: Versi 0.4.0, build, QA end-to-end, docs

**Files:**
- Modify: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md`, `CHANGELOG.md`, `docs/lhm-setup.md`

- [ ] **Step 1: Naikkan versi ke `0.4.0`** di `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`.

- [ ] **Step 2: Build + test**

Run:
```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo build --release --manifest-path src-tauri/Cargo.toml
cp src-tauri/target/release/pc-power-monitor.exe "dist/PC Power Monitor 0.4.0.exe"
```
Expected: semua test PASS, exe baru ada.

- [ ] **Step 3: QA manual via WebView2 remote debugging**

1. Matikan LHM (`Stop-Process -Name LibreHardwareMonitor -Force`) lalu jalankan exe dengan `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`.
2. Lewat CDP cek: `#lhm-bar` terlihat, `#source-label` = `Estimasi · LHM tidak terdeteksi`, `#lhm-btn` = `Nyalakan LHM`.
3. Klik `#lhm-btn` via CDP; setujui UAC bila muncul; tunggu ≤ 12 detik.
4. Cek: `#source-label` = `Live · Sensor (LHM)`, `#lhm-bar` hidden, `http://127.0.0.1:8085/data.json` 200, `schtasks /Query /TN LibreHardwareMonitor` ada, proses `LibreHardwareMonitor` jalan, `%APPDATA%\pc-power-monitor\history.jsonl` nambah dengan `cpu` > 0.
5. Cek mode manual: submit `source=manual`, bar tetap hidden; balikkan ke `auto`.
6. (Kalau memungkinkan) tes `Pasang LHM`: rename `C:\Tools\LibreHardwareMonitor` → `.bak`, klik tombol, tunggu, verifikasi extract + config + Live; hapus `.bak` setelah sukses.
7. Screenshot UI dengan bar tampil (opsional, taruh `docs/images/app-lhm-bar.png`).

- [ ] **Step 4: Update docs**

- `README.md`: fitur tombol Pasang/Nyalakan LHM + catatan UAC; bagian Pakai sebut 0.4.0.
- `CHANGELOG.md`: `## [0.4.0] - 2026-12-30` — Added tombol Pasang/Nyalakan LHM (download/extract/config/autostart/start via UAC), `meta.lhmInstalled`, `lhm_setup`; Fixed? (tidak ada).
- `docs/lhm-setup.md`: catatan di awal bahwa app bisa pasang/nyalakan LHM otomatis lewat tombol saat status `Estimasi`; panduan manual tetap untuk yang mau atur sendiri.

- [ ] **Step 5: Commit & push**

```bash
git add -A
git commit -m "feat: tombol Pasang/Nyalakan LHM + rilis 0.4.0"
git push origin master
```
