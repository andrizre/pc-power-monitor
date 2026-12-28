(function (root) {
  'use strict';
  const MAX_DT_MS = 10000;
  const fin = (n) => typeof n === 'number' && Number.isFinite(n);

  function totalWatts({ source, manualW, cpuW, gpuW, baselineW }) {
    const vals = source === 'manual' ? [manualW] : [cpuW, gpuW, baselineW];
    if (!vals.every(fin)) return { error: 'Input watt tidak valid.' };
    if (vals.some((v) => v < 0)) return { error: 'Watt tidak boleh negatif.' };
    return source === 'manual' ? manualW : cpuW + gpuW + baselineW;
  }

  function dayKey(t) {
    const d = new Date(t);
    return d.getFullYear() + '-' + String(d.getMonth() + 1).padStart(2, '0') + '-' + String(d.getDate()).padStart(2, '0');
  }
  const monthKey = (t) => dayKey(t).slice(0, 7);

  function kwhOf(samples) {
    let sum = 0;
    for (let i = 1; i < samples.length; i++) {
      const dt = samples[i].t - samples[i - 1].t;
      if (dt <= 0 || dt > MAX_DT_MS) continue;
      sum += samples[i].w * dt;
    }
    return sum / 3.6e6;
  }

  // energi per sampel: w_i * dt_i (dt ke sampel sebelumnya, gap > 10s = 0)
  function energies(samples) {
    const out = [];
    for (let i = 0; i < samples.length; i++) {
      let kwh = 0;
      if (i > 0) {
        const dt = samples[i].t - samples[i - 1].t;
        if (dt > 0 && dt <= MAX_DT_MS) kwh = samples[i].w * dt / 3.6e6;
      }
      out.push(kwh);
    }
    return out;
  }

  function summarize(samples, tariff, now = Date.now()) {
    const todayKey = dayKey(now), month = monthKey(now);
    const todaySamples = samples.filter((s) => dayKey(s.t) === todayKey);
    const todayKwh = kwhOf(todaySamples);
    const e = energies(samples);
    let monthKwh = 0;
    for (let i = 0; i < samples.length; i++) if (monthKey(samples[i].t) === month) monthKwh += e[i];
    const stats = { avgW: 0, maxW: 0, maxAt: null, minW: 0, minAt: null };
    if (todaySamples.length) {
      let sum = 0, max = todaySamples[0], min = todaySamples[0];
      for (const s of todaySamples) {
        sum += s.w;
        if (s.w > max.w) max = s;
        if (s.w < min.w) min = s;
      }
      stats.avgW = sum / todaySamples.length;
      stats.maxW = max.w; stats.maxAt = max.t;
      stats.minW = min.w; stats.minAt = min.t;
    }
    return {
      today: { kwh: todayKwh, cost: todayKwh * tariff },
      month: { kwh: monthKwh, cost: monthKwh * tariff },
      todayStats: stats,
    };
  }

  function historyByDay(samples, tariff, limit = 30) {
    const e = energies(samples);
    const groups = new Map();
    for (let i = 0; i < samples.length; i++) {
      const s = samples[i];
      const k = dayKey(s.t);
      if (!groups.has(k)) groups.set(k, { kwh: 0, sum: 0, n: 0, maxW: 0 });
      const g = groups.get(k);
      g.kwh += e[i];
      g.sum += s.w; g.n++;
      if (s.w > g.maxW) g.maxW = s.w;
    }
    return [...groups.entries()]
      .map(([date, g]) => ({ date, kwh: g.kwh, cost: g.kwh * tariff, avgW: g.sum / g.n, maxW: g.maxW }))
      .sort((a, b) => (a.date < b.date ? 1 : -1))
      .slice(0, limit);
  }

  function series24h(samples, now = Date.now()) {
    const from = now - 24 * 3600 * 1000;
    return samples.filter((s) => s.t >= from && s.t <= now).map((s) => ({ t: s.t, w: s.w }));
  }

  function series7d(samples, now = Date.now()) {
    const top = new Date(now);
    top.setMinutes(0, 0, 0);
    const t0 = top.getTime();
    const buckets = [];
    for (let i = 167; i >= 0; i--) buckets.push({ t: t0 - i * 3600 * 1000, sum: 0, n: 0 });
    const first = buckets[0].t;
    for (const s of samples) {
      if (s.t < first || s.t > t0 + 3600 * 1000 - 1) continue;
      const idx = Math.floor((s.t - first) / 3600000);
      if (buckets[idx]) { buckets[idx].sum += s.w; buckets[idx].n++; }
    }
    return buckets.map((b) => ({ t: b.t, w: b.n ? b.sum / b.n : null }));
  }

  function formatNumber(n, digits = 0) {
    return Number(n).toLocaleString('id-ID', { minimumFractionDigits: digits, maximumFractionDigits: digits });
  }
  function formatRupiah(n) { return 'Rp ' + formatNumber(n, 2); }

  const api = { MAX_DT_MS, totalWatts, kwhFromSamples: kwhOf, dayKey, summarize, historyByDay, series24h, series7d, formatNumber, formatRupiah };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.Calc = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
