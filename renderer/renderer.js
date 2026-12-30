(function () {
  'use strict';
  const $ = (id) => document.getElementById(id);
  const state = { config: null, range: '24h', series: [], points: [], lastSample: null, sampleCount: 0 };
  const LHM_DEFAULT_MSG = 'LHM belum aktif — watt CPU masih estimasi.';
  let lhmBusy = false;

  const pad2 = (n) => String(n).padStart(2, '0');
  const hhmm = (t) => { const d = new Date(t); return pad2(d.getHours()) + ':' + pad2(d.getMinutes()); };
  const hhmmss = (t) => hhmm(t) + ':' + pad2(new Date(t).getSeconds());
  const ddmm = (t) => { const d = new Date(t); return pad2(d.getDate()) + '/' + pad2(d.getMonth() + 1); };

  function applyStatus(meta) {
    const label = meta.source === 'manual'
      ? 'Manual · ' + Calc.formatNumber(meta.manualW) + ' W'
      : meta.lhm ? 'Live · Sensor (LHM)' : 'Estimasi · LHM tidak terdeteksi';
    $('source-label').textContent = label;
    $('status').classList.toggle('is-estimate', meta.source !== 'manual' && !meta.lhm);
    $('status').classList.toggle('is-manual', meta.source === 'manual');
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
  }

  function renderLive(s) {
    state.lastSample = s;
    const w = s.w;
    $('watt-value').textContent = Calc.formatNumber(Math.round(w));
    const base = state.config ? state.config.baselineW : 0;
    $('cpu-gpu').textContent = s.cpu === null
      ? 'Sumber manual · watt tetap'
      : 'CPU ' + Calc.formatNumber(s.cpu, 1) + ' W · GPU ' + Calc.formatNumber(s.gpu, 1) + ' W · Baseline ' + Calc.formatNumber(base) + ' W';
    const tariff = state.config ? state.config.tariff : 0;
    $('per-hour').textContent = Calc.formatRupiah(w * tariff / 1000);
    $('per-day').textContent = Calc.formatRupiah(w * 24 * tariff / 1000);
  }

  function renderSummary(s) {
    $('today-kwh').textContent = Calc.formatNumber(s.today.kwh, 3);
    $('today-cost').textContent = Calc.formatRupiah(s.today.cost);
    $('month-kwh').textContent = Calc.formatNumber(s.month.kwh, 3);
    $('month-cost').textContent = Calc.formatRupiah(s.month.cost);
    const st = s.todayStats;
    $('avg-w').textContent = st.avgW ? Calc.formatNumber(Math.round(st.avgW)) : '—';
    $('peak-w').textContent = st.maxW ? Calc.formatNumber(Math.round(st.maxW)) : '—';
    $('peak-meta').textContent = st.maxAt ? 'Pukul ' + hhmm(st.maxAt) + ' · terendah ' + Calc.formatNumber(Math.round(st.minW)) + ' W pukul ' + hhmm(st.minAt) : '—';
    $('avg-meta').textContent = '\u00a0';
  }

  function renderHistory(rows) {
    const body = $('hist-body');
    body.innerHTML = '';
    $('hist-empty').hidden = rows.length > 0;
    for (const r of rows) {
      const tr = document.createElement('tr');
      const cells = [r.date, Calc.formatNumber(r.kwh, 3), Calc.formatRupiah(r.cost), Calc.formatNumber(Math.round(r.avgW)) + ' W', Calc.formatNumber(Math.round(r.maxW)) + ' W'];
      for (const c of cells) { const td = document.createElement('td'); td.textContent = c; tr.appendChild(td); }
      body.appendChild(tr);
    }
  }

  function drawChart() {
    const canvas = $('chart');
    const wrap = canvas.parentElement;
    const W = wrap.clientWidth, H = wrap.clientHeight;
    if (!W || !H) return;
    const dpr = window.devicePixelRatio || 1;
    canvas.width = Math.round(W * dpr);
    canvas.height = Math.round(H * dpr);
    const ctx = canvas.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, W, H);
    ctx.font = '12px "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif';

    const pts = state.series;
    const valid = pts.filter((p) => p.w !== null && p.w !== undefined);
    state.points = [];
    $('chart-empty').hidden = valid.length > 0;
    if (!valid.length) return;

    const ml = 52, mr = 8, mt = 12, mb = 28;
    const pw = W - ml - mr, ph = H - mt - mb;
    let lo = Infinity, hi = -Infinity;
    for (const p of valid) { if (p.w < lo) lo = p.w; if (p.w > hi) hi = p.w; }
    if (hi === lo) { hi = lo + 10; lo = Math.max(0, lo - 10); }
    else { const pad = (hi - lo) * 0.08; hi += pad; lo = Math.max(0, lo - pad); }

    const now = Date.now();
    const t0 = state.range === '7d' ? pts[0].t : now - 24 * 3600000;
    const t1 = state.range === '7d' ? pts[pts.length - 1].t + 3600000 : now;
    const x = (t) => ml + ((t - t0) / Math.max(1, t1 - t0)) * pw;
    const y = (w) => mt + (1 - (w - lo) / (hi - lo)) * ph;

    // grid + y labels
    ctx.strokeStyle = '#DDD8CE'; ctx.lineWidth = 1;
    ctx.fillStyle = '#5A564E'; ctx.textAlign = 'right'; ctx.textBaseline = 'middle';
    for (let i = 0; i <= 3; i++) {
      const gy = mt + (ph * i) / 3;
      ctx.beginPath(); ctx.moveTo(ml, gy + 0.5); ctx.lineTo(W - mr, gy + 0.5); ctx.stroke();
      const val = hi - ((hi - lo) * i) / 3;
      ctx.fillText(Math.round(val) + ' W', ml - 6, gy);
    }

    // x labels
    ctx.textBaseline = 'top';
    const ticks = state.range === '7d' ? (pw < 700 ? 3 : 5) : (pw < 600 ? 3 : 5);
    for (let i = 0; i <= ticks; i++) {
      const t = t0 + ((t1 - t0) * i) / ticks;
      ctx.textAlign = i === 0 ? 'left' : i === ticks ? 'right' : 'center';
      ctx.fillText(state.range === '7d' ? ddmm(t) + ' ' + pad2(new Date(t).getHours()) + ':00' : hhmm(t), x(t), H - mb + 8);
    }

    // line + area, break on null
    let seg = [];
    const flush = () => {
      if (!seg.length) return;
      ctx.beginPath();
      seg.forEach((p, i) => { const px = x(p.t), py = y(p.w); if (i === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py); });
      ctx.strokeStyle = '#E30613'; ctx.lineWidth = 2; ctx.lineJoin = 'round'; ctx.stroke();
      ctx.lineTo(x(seg[seg.length - 1].t), mt + ph);
      ctx.lineTo(x(seg[0].t), mt + ph);
      ctx.closePath();
      ctx.fillStyle = 'rgba(227, 6, 19, 0.08)';
      ctx.fill();
      seg = [];
    };
    const maxGap = state.range === '7d' ? 3600000 * 1.5 : 30000;
    let lastT = null;
    for (let i = 0; i < pts.length; i++) {
      const p = pts[i];
      if (p.w === null || p.w === undefined) { flush(); lastT = null; continue; }
      if (lastT !== null && p.t - lastT > maxGap) flush();
      seg.push(p);
      state.points.push({ x: x(p.t), y: y(p.w), t: p.t, w: p.w });
      lastT = p.t;
    }
    flush();
  }

  function onHover(e) {
    const tooltip = $('tooltip');
    if (!state.points.length) { tooltip.hidden = true; return; }
    const rect = $('chart').getBoundingClientRect();
    const mx = e.clientX - rect.left;
    let best = state.points[0], bd = Infinity;
    for (const p of state.points) { const d = Math.abs(p.x - mx); if (d < bd) { bd = d; best = p; } }
    tooltip.hidden = false;
    tooltip.textContent = (state.range === '7d' ? ddmm(best.t) + ' ' + pad2(new Date(best.t).getHours()) + ':00' : hhmmss(best.t)) + ' · ' + Calc.formatNumber(Math.round(best.w)) + ' W';
    tooltip.style.left = Math.min(Math.max(best.x, 60), rect.width - 60) + 'px';
    tooltip.style.top = Math.max(24, best.y) + 'px';
  }

  let refreshSeq = 0;
  async function refreshAll() {
    const seq = ++refreshSeq;
    const range = state.range;
    const [summary, history, series, meta] = await Promise.all([
      window.api.getSummary(), window.api.getHistory(), window.api.getSeries(range), window.api.getMeta(),
    ]);
    if (seq !== refreshSeq) return;
    state.series = series;
    renderSummary(summary);
    renderHistory(history);
    applyStatus(meta);
    if (meta.version) $('version').textContent = 'v' + meta.version;
    drawChart();
  }

  async function loadConfig() {
    const cfg = await window.api.getConfig();
    state.config = cfg;
    const dec = (v) => String(v).replace('.', ',');
    $('tariff').value = dec(cfg.tariff);
    $('baseline').value = dec(cfg.baselineW);
    $('tdp').value = dec(cfg.tdpW);
    $('source').value = cfg.source;
    $('manual').value = dec(cfg.manualW);
    const presets = ['415', '605', '1352', '1444.7', '1699.53'];
    const match = presets.find((p) => Number(p) === cfg.tariff);
    $('preset').value = match || '';
    $('manual').disabled = cfg.source !== 'manual';
    $('autostart').checked = await window.api.getAutoStart();
  }

  $('preset').addEventListener('change', () => {
    if ($('preset').value !== '') $('tariff').value = $('preset').value;
  });
  $('tariff').addEventListener('input', () => {
    const presets = ['415', '605', '1352', '1444.7', '1699.53'];
    $('preset').value = presets.find((p) => Number(p) === Number(String($('tariff').value).replace(',', '.'))) || '';
  });
  $('source').addEventListener('change', () => {
    $('manual').disabled = $('source').value !== 'manual';
  });

  $('settings').addEventListener('submit', async (e) => {
    e.preventDefault();
    const num = (id) => { const v = $(id).value.trim().replace(',', '.'); return v === '' ? NaN : Number(v); };
    const cfg = {
      tariff: num('tariff'),
      baselineW: num('baseline'),
      tdpW: num('tdp'),
      source: $('source').value,
      manualW: num('manual'),
    };
    const res = await window.api.saveConfig(cfg);
    const errEl = $('settings-error');
    const fields = { tariff: 'tariff', baselineW: 'baseline', tdpW: 'tdp', manualW: 'manual', source: 'source' };
    document.querySelectorAll('#settings [aria-invalid]').forEach((el) => el.removeAttribute('aria-invalid'));
    if (res.error) {
      const names = { tariff: 'Tarif', baselineW: 'Baseline', tdpW: 'TDP', manualW: 'Watt manual', source: 'Sumber' };
      errEl.className = 'form-msg error';
      errEl.textContent = res.error.replace(/^Nilai (\w+) tidak valid\.$/, (m, k) => {
        if (fields[k]) $(fields[k]).setAttribute('aria-invalid', 'true');
        return 'Nilai ' + (names[k] || k) + ' tidak valid.';
      });
      return;
    }
    state.config = res.config;
    errEl.className = 'form-msg ok';
    errEl.textContent = 'Pengaturan tersimpan.';
    await loadConfig();
    if (state.lastSample) renderLive(state.lastSample);
    await refreshAll();
  });

  $('autostart').addEventListener('change', async () => {
    const actual = await window.api.setAutoStart($('autostart').checked);
    $('autostart').checked = actual;
  });

  $('reset-history').addEventListener('click', async () => {
    if (!window.confirm('Hapus semua history pemakaian? Pengaturan tetap disimpan.')) return;
    await window.api.clearHistory();
    await refreshAll();
    if (state.lastSample) renderLive(state.lastSample);
  });

  document.querySelectorAll('.seg button').forEach((btn) => {
    btn.addEventListener('click', async () => {
      state.range = btn.id === 'range-7d' ? '7d' : '24h';
      $('range-24h').setAttribute('aria-pressed', String(state.range === '24h'));
      $('range-7d').setAttribute('aria-pressed', String(state.range === '7d'));
      state.series = await window.api.getSeries(state.range);
      drawChart();
    });
  });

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

  $('chart').addEventListener('mousemove', onHover);
  $('chart').addEventListener('mouseleave', () => { $('tooltip').hidden = true; });

  let resizeTimer;
  window.addEventListener('resize', () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(drawChart, 150); });

  window.api.onSample((sample) => {
    renderLive(sample);
    state.sampleCount++;
    if (state.sampleCount % 5 === 0) refreshAll().catch(console.error);
  });

  (async () => {
    await loadConfig();
    await refreshAll();
  })().catch(console.error);
})();
