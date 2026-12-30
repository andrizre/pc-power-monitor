---
version: 1
slug: "src-app-rs"
primary_target: "src/app.rs"
related_targets: []
---

# Surface brief — PC Power Monitor native UI (iced)

## Scope

Whole main window of the native Rust app (iced): top bar/tabs (Pantau, Riwayat, Pengaturan), live watt + cost hero, 24h/7d chart, today/month summary, 90-day history, settings form, LHM setup bar, update check area. Tray icon/menu and dialogs inherit the same tokens.

## Mode

Operate — repeated quick glances and occasional settings; the world lends type, palette, density, and one signature move; layout and controls stay standard.

## Audience

Windows PC owners (personal + Indonesian tech/DIY community) checking watt and rupiah cost at home while working or gaming, mostly running in tray.

## Job

Answer "berapa watt dan berapa rupiah listrik PC saya sekarang / hari ini" in seconds; keep app light and honest about data source (Live LHM / Estimasi / Manual).

## Proof

Tested vs wall meter: ~1–10 W difference with LHM, ~1–20 W without; portable exe; local data; MIT; v0.4.0 config/history compatible.

## Constraints

Pure Rust (iced), no WebView/HTML/JS; Windows first; feature parity v0.4.0 plus update check; Indonesian UI; max 2 font families; palette ≤5 roles; 8px spacing grid; charts: integer Y ticks, subtle horizontal grid, area+line, hover crosshair+tooltip, gap breaks, 24 Jam / 7 Hari toggle, empty state.

## Direction contract

### THESIS

PC Power Monitor reads like a PLN electricity token receipt: a warm paper strip on a desk holding one big live watt numeral and the rupiah total, beside a blue-ink chart card. The category default (dark dashboard with neon accent cards) is refused.

### OWN-WORLD

Warm desk `#E9E6DC`, receipt paper `#F7F5EE`, ink `#1A1A1A`, PLN blue `#0E3A8C`, stamp red `#D62828`, with warning tint `#FFF1D6` and hairline `#C9C4B5` rules. Two families: Barlow Condensed for numerals and headings, Share Tech Mono for receipt lines, labels, and table rows. Scalloped paper edge, dashed receipt rules, dotted leaders, square corners, blue header bar with a red 4px base rule.

### STORY

Visitor opens the app and sees a receipt: "STRUK PEMAKAIAN LISTRIK" with the date, a red-bordered warning strip + PASANG LHM button when CPU watt is still estimated, the 98px live watt numeral with blue unit, rupiah per hour/day in red, dotted-leader breakdown lines (CPU, GPU, baseline, tariff), then today/month totals and average/peak. Right side holds the blue-ink 24h/7d chart with red dashed average line, the last three daily rows, and three summary cards (Hari Ini, Bulan Ini, Puncak).

### FIRST VIEWPORT

1100×760 window: 56px blue top bar + 4px red base rule (brand "PC POWER MONITOR / STRUK LISTRIK", tabs Pantau/Riwayat/Pengaturan, status pill). Main two-column grid: 392px receipt paper (scalloped edges, shadow) and fluid right column with chart card (1fr), Riwayat Harian card, and three summary cards. Signature move: scalloped receipt strip with 98px watt numeral, dotted-leader lines, and blue/red ink chart.

### FORM

User-picked direction "Struk Token PLN" — candidate 1 of 7 grounded directions (Struk Token PLN, Papan Tulis Warung, Rapor Sekolah, Label Komponen, Papan Skor Bulutangkis, Layar LCD HP Jadul, Sampul Majalah PC). Replaces the rolled "Label Komponen". Sketch: `.impeccable/mocks/decision/model-pick.html`. SEED REFERENCE seed:d6306f9d87a061c6.

### FINISH

"unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"

## Open decisions

- Update checker placement: Pengaturan tab section "Versi & Update" plus subtle badge/banner when newer release found; check via GitHub Releases API on demand and once at startup.
- Icons embedded as PNG (iced image widget) from existing icons/icon.png.
