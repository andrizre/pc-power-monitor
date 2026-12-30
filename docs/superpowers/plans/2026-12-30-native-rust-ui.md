# Plan — Rewrite UI native Rust (iced) v0.5.0

Spec: `docs/superpowers/specs/2026-12-30-native-rust-ui-design.md`. Brief: `.impeccable/surfaces/src-app-rs.md` (direction Label Komponen, seed:d6306f9d87a061c6).

## Tasks

1. **Crate root + deps** — `Cargo.toml` (iced 0.14, serde, serde_json, chrono, ureq 2, windows-sys, tray-icon 0.29, auto-launch 0.6, single-instance 0.3, png). Assets: fonts (Barlow Condensed 600/700, Share Tech Mono), icons. Delete `src-tauri/`, `renderer/`, `test/`, `package*.json`, `build/` after porting.
2. **Core logic (TDD)** — `src/calc.rs` (types Summary/HistoryRow/SeriesPoint, summarize, history_by_day, series_24h, series_7d, formatting id-ID), `src/store.rs` (Config, Sample, validate/load/save, history jsonl, prune), `src/lhm.rs` (apply_lhm_config, setup_result, run_lhm_setup), `src/sensors.rs` (LHM parse, nvidia line, cpu load, poll_once), `src/update.rs` (semver compare, GitHub latest parse, check). Unit tests ported from 11 Rust tests + calc coverage + update tests.
3. **Platform** — `src/platform.rs`: single-instance channel, tray (tray-icon on main thread, receivers polled by iced tick, tooltip update), autostart via auto-launch, legacy registry cleanup `com.harit.pcpower`, open URL.
4. **App shell (iced)** — `src/app.rs`, `src/ui/theme.rs`, `src/ui/chart.rs`: state, Message, update, view, subscription; top bar/tabs, LHM bar, spec-plate hero, chart canvas (integer Y ticks, grid, area+line, gap breaks, hover crosshair+tooltip, 24 Jam/7 Hari toggle, empty state), summary cards, history table, settings form + validation, reset confirm dialog, update section + top-bar badge, footer.
5. **QA** — `cargo test`, build release exe, live QA (LHM live, estimasi, manual, LHM button, save/validation, reset, range toggle, hover, resize, tray click/menu, close→tray, autostart, single instance, `--autostart`, update check), measure RAM/CPU/exe.
6. **Finish** — impeccable finish review + detect (native notes), DESIGN.md + `.impeccable/design.json` via documenter, README/CHANGELOG/workflow/version 0.5.0, commit.

## Key decisions

- Direction: Label Komponen (matte black #141511, panel #1B1C17, kraft #C9A66B, yellow #F2C230, paper #F4F1E8, red #D8432F). Fonts: Barlow Condensed + Share Tech Mono.
- Update check: GitHub Releases API `/releases/latest`, semver compare, auto-check once at startup + button in Pengaturan, badge in top bar when available.
- State shared `Arc<Mutex<Core>>`; worker thread polls every 2s; UI channel events drained by 200ms tick subscription.
- Window 1100×760 min 880×600; close hides to tray (`exit_on_close_request: false`); `--autostart` starts hidden; tray left click toggles; menu Tampilkan/Keluar.
