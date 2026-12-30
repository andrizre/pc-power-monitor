#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use chrono::{Local, TimeZone, Timelike};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State,
};
use tauri_plugin_autostart::ManagerExt as _;

const MAX_DT_MS: i64 = 10000;
const LHM_URL: &str = "http://127.0.0.1:8085/data.json";
const KEEP_DAYS: i64 = 90;
static QUITTING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    tariff: f64,
    baseline_w: f64,
    tdp_w: f64,
    source: String,
    manual_w: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self { tariff: 1444.7, baseline_w: 50.0, tdp_w: 65.0, source: "auto".into(), manual_w: 200.0 }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Sample {
    t: i64,
    w: f64,
    #[serde(default)]
    cpu: Option<f64>,
    #[serde(default)]
    gpu: Option<f64>,
}

struct AppState {
    dir: PathBuf,
    config: Mutex<Config>,
    samples: Mutex<Vec<Sample>>,
    lhm: AtomicBool,
    cpu_prev: Mutex<Option<(u64, u64)>>,
}

// ---------- calc (port dari renderer/calc.js) ----------

fn day_key(t: i64) -> String {
    Local.timestamp_millis_opt(t).single().map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}
fn month_key(t: i64) -> String {
    day_key(t).chars().take(7).collect()
}

fn energy_at(prev: Option<&Sample>, cur: &Sample) -> f64 {
    if let Some(p) = prev {
        let dt = cur.t - p.t;
        if dt > 0 && dt <= MAX_DT_MS {
            return cur.w * dt as f64 / 3.6e9;
        }
    }
    0.0
}

fn kwh_of(samples: &[&Sample]) -> f64 {
    (1..samples.len()).map(|i| energy_at(Some(samples[i - 1]), samples[i])).sum()
}

fn energies(samples: &[Sample]) -> Vec<f64> {
    (0..samples.len()).map(|i| energy_at(if i > 0 { Some(&samples[i - 1]) } else { None }, &samples[i])).collect()
}

fn summarize(samples: &[Sample], tariff: f64, now: i64) -> Value {
    let today_key = day_key(now);
    let month = month_key(now);
    let today: Vec<&Sample> = samples.iter().filter(|s| day_key(s.t) == today_key).collect();
    let today_kwh = kwh_of(&today);
    let e = energies(samples);
    let month_kwh: f64 = samples.iter().zip(&e).filter(|(s, _)| month_key(s.t) == month).map(|(_, v)| *v).sum();

    let (avg_w, max_w, max_at, min_w, min_at) = if let Some(first) = today.first() {
        let mut sum = 0.0;
        let mut max = *first;
        let mut min = *first;
        for s in &today {
            sum += s.w;
            if s.w > max.w { max = s; }
            if s.w < min.w { min = s; }
        }
        (sum / today.len() as f64, max.w, Some(max.t), min.w, Some(min.t))
    } else {
        (0.0, 0.0, None, 0.0, None)
    };

    json!({
        "today": { "kwh": today_kwh, "cost": today_kwh * tariff },
        "month": { "kwh": month_kwh, "cost": month_kwh * tariff },
        "todayStats": { "avgW": avg_w, "maxW": max_w, "maxAt": max_at, "minW": min_w, "minAt": min_at },
    })
}

fn history_by_day(samples: &[Sample], tariff: f64, limit: usize) -> Value {
    let e = energies(samples);
    let mut order: Vec<String> = Vec::new();
    let mut groups: HashMap<String, (f64, f64, usize, f64)> = HashMap::new();
    for (i, s) in samples.iter().enumerate() {
        let k = day_key(s.t);
        let g = groups.entry(k.clone()).or_insert_with(|| {
            order.push(k.clone());
            (0.0, 0.0, 0, 0.0)
        });
        g.0 += e[i];
        g.1 += s.w;
        g.2 += 1;
        if s.w > g.3 { g.3 = s.w; }
    }
    let mut rows: Vec<Value> = order
        .into_iter()
        .map(|date| {
            let (kwh, sum, n, max_w) = groups[&date];
            json!({ "date": date, "kwh": kwh, "cost": kwh * tariff, "avgW": sum / n as f64, "maxW": max_w })
        })
        .collect();
    rows.sort_by(|a, b| b["date"].as_str().cmp(&a["date"].as_str()));
    rows.truncate(limit);
    Value::Array(rows)
}

fn series_24h(samples: &[Sample], now: i64) -> Value {
    let from = now - 24 * 3600 * 1000;
    let out: Vec<Value> = samples.iter().filter(|s| s.t >= from && s.t <= now).map(|s| json!({ "t": s.t, "w": s.w })).collect();
    Value::Array(out)
}

fn series_7d(samples: &[Sample], now: i64) -> Value {
    let top = Local.timestamp_millis_opt(now).single().map(|d| d.with_minute(0).unwrap().with_second(0).unwrap().with_nanosecond(0).unwrap().timestamp_millis()).unwrap_or(now);
    let first = top - 167 * 3600 * 1000;
    let mut buckets = vec![(0.0f64, 0usize); 168];
    for s in samples {
        if s.t < first || s.t > top + 3600 * 1000 - 1 { continue; }
        let idx = ((s.t - first) / 3600000) as usize;
        if let Some(b) = buckets.get_mut(idx) {
            b.0 += s.w;
            b.1 += 1;
        }
    }
    let out: Vec<Value> = buckets
        .iter()
        .enumerate()
        .map(|(i, (sum, n))| {
            let t = first + i as i64 * 3600000;
            json!({ "t": t, "w": if *n > 0 { Value::from(sum / *n as f64) } else { Value::Null } })
        })
        .collect();
    Value::Array(out)
}

// ---------- store ----------

fn data_dir() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join("pc-power-monitor")
}

fn validate_config(v: &Value) -> Result<Config, String> {
    let obj = v.as_object().ok_or("Config tidak valid.")?;
    let num = |key: &str, ok: fn(f64) -> bool| -> Result<f64, String> {
        match obj.get(key).and_then(|x| x.as_f64()) {
            Some(n) if n.is_finite() && ok(n) => Ok(n),
            _ => Err(format!("Nilai {key} tidak valid.")),
        }
    };
    let source = match obj.get("source").and_then(|x| x.as_str()) {
        Some(s) if s == "auto" || s == "manual" => s.to_string(),
        _ => return Err("Nilai source tidak valid.".into()),
    };
    Ok(Config {
        tariff: num("tariff", |n| n > 0.0)?,
        baseline_w: num("baselineW", |n| (0.0..=1000.0).contains(&n))?,
        tdp_w: num("tdpW", |n| (1.0..=500.0).contains(&n))?,
        source,
        manual_w: num("manualW", |n| (0.0..=5000.0).contains(&n))?,
    })
}

fn load_config(dir: &Path) -> Config {
    let mut cfg = Config::default();
    let Ok(text) = fs::read_to_string(dir.join("config.json")) else { return cfg };
    let Ok(v) = serde_json::from_str::<Value>(&text) else { return cfg };
    let Some(obj) = v.as_object() else { return cfg };
    if let Some(n) = obj.get("tariff").and_then(|x| x.as_f64()).filter(|n| n.is_finite() && *n > 0.0) { cfg.tariff = n; }
    if let Some(n) = obj.get("baselineW").and_then(|x| x.as_f64()).filter(|n| n.is_finite() && (0.0..=1000.0).contains(n)) { cfg.baseline_w = n; }
    if let Some(n) = obj.get("tdpW").and_then(|x| x.as_f64()).filter(|n| n.is_finite() && (1.0..=500.0).contains(n)) { cfg.tdp_w = n; }
    if let Some(n) = obj.get("manualW").and_then(|x| x.as_f64()).filter(|n| n.is_finite() && (0.0..=5000.0).contains(n)) { cfg.manual_w = n; }
    if let Some(s) = obj.get("source").and_then(|x| x.as_str()).filter(|s| *s == "auto" || *s == "manual") { cfg.source = s.to_string(); }
    cfg
}

fn save_config(dir: &Path, cfg: &Config) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(dir.join("config.json"), text).map_err(|e| e.to_string())
}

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

fn read_samples(dir: &Path) -> Vec<Sample> {
    let Ok(text) = fs::read_to_string(dir.join("history.jsonl")) else { return Vec::new() };
    text.lines().filter_map(|line| serde_json::from_str::<Sample>(line).ok()).collect()
}

fn append_sample(dir: &Path, sample: &Sample) {
    if fs::create_dir_all(dir).is_err() { return; }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(dir.join("history.jsonl")) {
        let _ = writeln!(f, "{}", serde_json::to_string(sample).unwrap_or_default());
    }
}

fn prune_older_than(dir: &Path, days: i64, now: i64, samples: &mut Vec<Sample>) {
    let cutoff = now - days * 86400000;
    let before = samples.len();
    samples.retain(|s| s.t >= cutoff);
    if samples.len() == before { return; }
    let body: String = samples.iter().filter_map(|s| serde_json::to_string(s).ok()).map(|l| l + "\n").collect();
    let _ = fs::write(dir.join("history.jsonl"), body);
}

// ---------- LHM setup ----------

const LHM_DIR: &str = r"C:\Tools\LibreHardwareMonitor";
const LHM_SETUP_PS1: &str = include_str!("../lhm-setup.ps1");

fn lhm_exe_path() -> PathBuf { Path::new(LHM_DIR).join("LibreHardwareMonitor.exe") }
fn lhm_installed() -> bool { lhm_exe_path().is_file() }

fn setup_result(result_text: &str) -> Result<(), String> {
    let t = result_text.trim_start_matches('\u{feff}').trim();
    if t == "OK" { return Ok(()); }
    if t.is_empty() { return Err("Pemasangan LHM gagal.".into()); }
    Err(t.strip_prefix("ERR:").unwrap_or(t).to_string())
}

fn run_lhm_setup() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::SeqCst) { return Err("Pemasangan LHM sedang berjalan.".into()); }
    struct Unbusy;
    impl Drop for Unbusy { fn drop(&mut self) { BUSY.store(false, Ordering::SeqCst); } }
    let _unbusy = Unbusy;

    let tmp = std::env::temp_dir();
    let tag = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
    );
    let script = tmp.join(format!("pc-power-monitor-lhm-setup-{tag}.ps1"));
    let cfg_src = tmp.join(format!("pc-power-monitor-lhm-{tag}.config"));
    let result = tmp.join(format!("pc-power-monitor-lhm-{tag}.txt"));
    let out = (|| -> Result<(), String> {
        let existing = match fs::read_to_string(Path::new(LHM_DIR).join("LibreHardwareMonitor.config")) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("Gagal membaca config LHM: {e}")),
        };
        fs::write(&cfg_src, apply_lhm_config(&existing)).map_err(|e| format!("Gagal menulis config sementara: {e}"))?;
        fs::write(&script, LHM_SETUP_PS1).map_err(|e| format!("Gagal menulis script sementara: {e}"))?;
        let mut child = Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script)
            .arg("-ConfigSource").arg(&cfg_src)
            .arg("-ResultFile").arg(&result)
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| format!("Gagal menjalankan PowerShell: {e}"))?;
        // Outer PowerShell exits right after UAC; elevated child writes $result when done.
        let mut text = String::new();
        for _ in 0..720 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if let Ok(t) = fs::read_to_string(&result) {
                if !t.trim_start_matches('\u{feff}').trim().is_empty() { text = t; break; }
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        if text.is_empty() { return Err("Waktu pemasangan LHM habis.".into()); }
        setup_result(&text)
    })();
    let _ = fs::remove_file(&script);
    let _ = fs::remove_file(&cfg_src);
    let _ = fs::remove_file(&result);
    out
}

#[tauri::command]
async fn lhm_setup() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(run_lhm_setup).await.map_err(|e| e.to_string())?
}

// ---------- sensors ----------

fn parse_number_line(out: &str) -> Option<f64> {
    let first = out.lines().map(str::trim).find(|l| !l.is_empty())?;
    if first.is_empty() || !first.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+')) {
        return None;
    }
    let n: f64 = first.parse().ok()?;
    n.is_finite().then_some(n)
}

// LHM: "41.5 W" / "41.5" -> ambil angka di awal string (seperti parseFloat)
fn parse_leading_number(s: &str) -> Option<f64> {
    let t = s.trim_start();
    let end = t.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))).unwrap_or(t.len());
    let n: f64 = t[..end].parse().ok()?;
    n.is_finite().then_some(n)
}

fn parse_lhm_data(root: &Value) -> Option<f64> {
    fn walk(node: &Value) -> Option<f64> {
        if let Some(obj) = node.as_object() {
            let is_pkg = obj.get("Text").and_then(|v| v.as_str()).map(|s| s.trim() == "CPU Package").unwrap_or(false);
            if is_pkg {
                if let Some(val) = obj.get("Value").and_then(|v| v.as_str()) {
                    if let Some(n) = parse_leading_number(val) {
                        return Some(n);
                    }
                }
            }
            if let Some(children) = obj.get("Children").and_then(|v| v.as_array()) {
                for c in children {
                    if let Some(n) = walk(c) { return Some(n); }
                }
            }
        }
        None
    }
    walk(root)
}

fn read_lhm() -> Option<f64> {
    let body = ureq::get(LHM_URL).timeout(Duration::from_millis(2000)).call().ok()?.into_string().ok()?;
    let v: Value = serde_json::from_str(&body).ok()?;
    parse_lhm_data(&v)
}

fn read_nvidia() -> Option<f64> {
    use std::os::windows::process::CommandExt;
    let mut child = Command::new("nvidia-smi")
        .args(["--query-gpu=power.draw", "--format=csv,noheader,nounits"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_millis(1500);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    parse_number_line(&String::from_utf8_lossy(&out.stdout))
}

fn cpu_times() -> Option<(u64, u64)> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    let mut idle = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let mut kernel = idle;
    let mut user = idle;
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    if ok == 0 { return None; }
    let f = |ft: FILETIME| ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64;
    Some((f(idle), f(kernel) + f(user)))
}

fn cpu_load(prev: Option<(u64, u64)>, cur: (u64, u64)) -> f64 {
    match prev {
        Some((pi, pt)) if cur.1 > pt => {
            let di = cur.0.saturating_sub(pi);
            let dt = (cur.1 - pt) as f64;
            (1.0 - di as f64 / dt).clamp(0.0, 1.0)
        }
        _ => 0.0,
    }
}

fn round1(n: f64) -> f64 { (n * 10.0).round() / 10.0 }

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn poll_once(app: &AppHandle) {
    let state = app.state::<AppState>();
    let cfg = state.config.lock().unwrap().clone();

    let gpu_raw = read_nvidia().unwrap_or(0.0);
    let (cpu_w, lhm_ok) = match read_lhm() {
        Some(v) => (v.max(0.0), true),
        None => {
            let cur = cpu_times();
            let mut prev = state.cpu_prev.lock().unwrap();
            let load = cpu_load(*prev, cur.unwrap_or((0, 0)));
            *prev = cur;
            (load.clamp(0.0, 1.0) * cfg.tdp_w, false)
        }
    };
    state.lhm.store(lhm_ok, Ordering::SeqCst);

    let manual = cfg.source == "manual";
    let total = if manual { cfg.manual_w } else { cpu_w + gpu_raw + cfg.baseline_w };
    if !total.is_finite() || total < 0.0 { return; }

    let sample = Sample {
        t: now_ms(),
        w: round1(total),
        cpu: if manual { None } else { Some(round1(cpu_w)) },
        gpu: if manual { None } else { Some(round1(gpu_raw)) },
    };

    append_sample(&state.dir, &sample);
    {
        let mut samples = state.samples.lock().unwrap();
        samples.push(sample.clone());
        let cutoff = sample.t - KEEP_DAYS * 86400000;
        if samples.first().map(|s| s.t < cutoff).unwrap_or(false) {
            samples.retain(|s| s.t >= cutoff);
        }
    }
    let _ = app.emit("sample", &sample);
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(format!("PC: {} W", sample.w)));
    }
}

// ---------- commands ----------

#[tauri::command]
fn config_get(state: State<AppState>) -> Config {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn config_save(state: State<AppState>, cfg: Value) -> Value {
    match validate_config(&cfg) {
        Ok(valid) => match save_config(&state.dir, &valid) {
            Ok(()) => {
                *state.config.lock().unwrap() = valid.clone();
                json!({ "ok": true, "config": valid })
            }
            Err(e) => json!({ "error": e }),
        },
        Err(e) => json!({ "error": e }),
    }
}

#[tauri::command]
fn summary_get(state: State<AppState>) -> Value {
    let tariff = state.config.lock().unwrap().tariff;
    summarize(&state.samples.lock().unwrap(), tariff, now_ms())
}

#[tauri::command]
fn history_get(state: State<AppState>) -> Value {
    let tariff = state.config.lock().unwrap().tariff;
    history_by_day(&state.samples.lock().unwrap(), tariff, 30)
}

#[tauri::command]
fn history_clear(state: State<AppState>) -> bool {
    state.samples.lock().unwrap().clear();
    let _ = fs::create_dir_all(&state.dir);
    fs::write(state.dir.join("history.jsonl"), "").is_ok()
}

#[tauri::command]
fn series_get(state: State<AppState>, range: String) -> Value {
    let samples = state.samples.lock().unwrap();
    if range == "7d" { series_7d(&samples, now_ms()) } else { series_24h(&samples, now_ms()) }
}

#[tauri::command]
fn meta_get(app: AppHandle, state: State<AppState>) -> Value {
    let cfg = state.config.lock().unwrap().clone();
    json!({
        "lhm": state.lhm.load(Ordering::SeqCst),
        "lhmInstalled": lhm_installed(),
        "source": cfg.source,
        "manualW": cfg.manual_w,
        "now": now_ms(),
        "version": app.package_info().version.to_string(),
    })
}

#[tauri::command]
fn autostart_get(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn autostart_set(app: AppHandle, enabled: bool) -> bool {
    let mgr = app.autolaunch();
    let _ = if enabled { mgr.enable() } else { mgr.disable() };
    mgr.is_enabled().unwrap_or(false)
}

// ---------- app ----------

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn main() {
    let dir = data_dir();
    let _ = fs::create_dir_all(&dir);
    let config = load_config(&dir);
    let mut samples = read_samples(&dir);
    prune_older_than(&dir, KEEP_DAYS, now_ms(), &mut samples);

    let state = AppState {
        dir,
        config: Mutex::new(config),
        samples: Mutex::new(samples),
        lhm: AtomicBool::new(false),
        cpu_prev: Mutex::new(cpu_times()),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--autostart"])))
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            config_get, config_save, summary_get, history_get, history_clear, series_get, meta_get, autostart_get, autostart_set, lhm_setup
        ])
        .setup(|app| {
            let show_i = MenuItem::with_id(app, "show", "Tampilkan", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let menu = Menu::with_items(app, &[&show_i, &sep, &quit_i])?;

            let mut tray = TrayIconBuilder::with_id("main-tray")
                .tooltip("PC Power Monitor")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => show_main(app),
                    "quit" => {
                        QUITTING.store(true, Ordering::SeqCst);
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            if w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false) {
                                let _ = w.hide();
                            } else {
                                show_main(app);
                            }
                        }
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            if let Some(win) = app.get_webview_window("main") {
                let w = win.clone();
                win.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        if !QUITTING.load(Ordering::SeqCst) {
                            api.prevent_close();
                            let _ = w.hide();
                        }
                    }
                });
                if std::env::args().any(|a| a == "--autostart") {
                    let _ = win.hide();
                }
            }

            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                poll_once(&handle);
                std::thread::sleep(Duration::from_secs(2));
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running PC Power Monitor");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: i64, w: f64) -> Sample {
        Sample { t, w, cpu: None, gpu: None }
    }

    #[test]
    fn kwh_uses_actual_dt_and_ignores_gaps() {
        let one_sec = vec![s(0, 100.0), s(2000, 100.0), s(4000, 100.0)];
        let refs: Vec<&Sample> = one_sec.iter().collect();
        assert!((kwh_of(&refs) - 100.0 * 2000.0 * 2.0 / 3.6e9).abs() < 1e-15);
        let gap_samples = [s(0, 100.0), s(60000, 100.0)];
        let gap: Vec<&Sample> = gap_samples.iter().collect();
        assert_eq!(kwh_of(&gap), 0.0);
        let edge_samples = [s(0, 100.0), s(9000, 100.0)];
        let edge: Vec<&Sample> = edge_samples.iter().collect();
        assert!((kwh_of(&edge) - 100.0 * 9000.0 / 3.6e9).abs() < 1e-15);
    }

    #[test]
    fn seventy_watt_one_hour_is_0_07_kwh_and_rp_101_13() {
        let samples: Vec<Sample> = (0..=1800).map(|i| s(i * 2000, 70.0)).collect();
        let refs: Vec<&Sample> = samples.iter().collect();
        assert!((kwh_of(&refs) - 0.07).abs() < 1e-6);
        let now = samples.last().unwrap().t + 1;
        let sum = summarize(&samples, 1444.7, now);
        assert!((sum["month"]["cost"].as_f64().unwrap() - 101.13).abs() < 0.01);
        assert!((sum["today"]["kwh"].as_f64().unwrap() - 0.07).abs() < 1e-6);
    }

    #[test]
    fn summarize_stats_and_history() {
        let now = Local.with_ymd_and_hms(2026, 12, 30, 12, 0, 0).unwrap().timestamp_millis();
        let samples = vec![s(now - 4000, 100.0), s(now - 2000, 60.0), s(now, 80.0)];
        let sum = summarize(&samples, 1000.0, now);
        let st = &sum["todayStats"];
        assert_eq!(st["avgW"].as_f64().unwrap(), 80.0);
        assert_eq!(st["maxW"].as_f64().unwrap(), 100.0);
        assert_eq!(st["minW"].as_f64().unwrap(), 60.0);
        assert_eq!(st["maxAt"].as_i64().unwrap(), now - 4000);
        let hist = history_by_day(&samples, 1000.0, 30);
        let rows = hist.as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["maxW"].as_f64().unwrap(), 100.0);
        assert_eq!(rows[0]["date"].as_str().unwrap(), "2026-12-30");
    }

    #[test]
    fn series_7d_has_168_buckets_and_null_for_empty() {
        let now = Local.with_ymd_and_hms(2026, 12, 30, 12, 34, 0).unwrap().timestamp_millis();
        let samples = vec![s(now, 50.0), s(now - 1000, 70.0)];
        let out = series_7d(&samples, now);
        let arr = out.as_array().unwrap();
        assert_eq!(arr.len(), 168);
        assert_eq!(arr[167]["w"].as_f64().unwrap(), 60.0);
        assert!(arr[0]["w"].is_null());
    }

    #[test]
    fn lhm_parse_finds_cpu_package() {
        let data = json!({
            "Text": "Sensor",
            "Children": [
                { "Text": "GPU", "Value": "12 W", "Children": [] },
                { "Text": "CPU", "Children": [
                    { "Text": "CPU Package", "Value": "41.5 W" }
                ]}
            ]
        });
        assert_eq!(parse_lhm_data(&data), Some(41.5));
        assert_eq!(parse_lhm_data(&json!({ "Text": "x" })), None);
    }

    #[test]
    fn sensor_line_parsing_rejects_junk() {
        assert_eq!(parse_number_line("16.17\n"), Some(16.17));
        assert_eq!(parse_number_line("[N/A]\n"), None);
        assert_eq!(parse_number_line("nan"), None);
        assert_eq!(parse_number_line(""), None);
    }

    #[test]
    fn cpu_load_and_estimate() {
        assert_eq!(cpu_load(None, (10, 100)), 0.0);
        assert!((cpu_load(Some((10, 100)), (30, 200)) - 0.8).abs() < 1e-9);
        assert_eq!(cpu_load(Some((10, 100)), (10, 100)), 0.0);
    }

    #[test]
    fn config_validation_and_store_roundtrip() {
        let bad = json!({ "tariff": -1, "baselineW": 50, "tdpW": 65, "source": "auto", "manualW": 200 });
        assert_eq!(validate_config(&bad).unwrap_err(), "Nilai tariff tidak valid.");
        let good = json!({ "tariff": 1352, "baselineW": 50, "tdpW": 65, "source": "manual", "manualW": 250 });
        let cfg = validate_config(&good).unwrap();
        assert_eq!(cfg.tariff, 1352.0);
        assert_eq!(cfg.source, "manual");

        let dir = std::env::temp_dir().join(format!("ppm-test-{}", now_ms()));
        fs::create_dir_all(&dir).unwrap();
        save_config(&dir, &cfg).unwrap();
        let loaded = load_config(&dir);
        assert_eq!(loaded.tariff, 1352.0);
        assert_eq!(loaded.manual_w, 250.0);

        append_sample(&dir, &s(1000, 42.5));
        append_sample(&dir, &s(2000, 43.5));
        let mut samples = read_samples(&dir);
        assert_eq!(samples.len(), 2);
        prune_older_than(&dir, KEEP_DAYS, 2000 + KEEP_DAYS * 86400000, &mut samples);
        assert_eq!(samples.len(), 1);
        assert_eq!(read_samples(&dir).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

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

    #[test]
    fn setup_result_reads_bom_and_status() {
        assert_eq!(setup_result("\u{feff}OK\r\n"), Ok(()));
        assert_eq!(setup_result("OK"), Ok(()));
        assert_eq!(setup_result("\u{feff}ERR:Izin admin dibatalkan."), Err("Izin admin dibatalkan.".into()));
        assert_eq!(setup_result("ERR:Download LHM gagal."), Err("Download LHM gagal.".into()));
        assert_eq!(setup_result(""), Err("Pemasangan LHM gagal.".into()));
        assert_eq!(setup_result("\u{feff}"), Err("Pemasangan LHM gagal.".into()));
    }
}
