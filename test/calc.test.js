const test = require('node:test');
const assert = require('node:assert/strict');
const C = require('../renderer/calc.js');

const HOUR = 3600 * 1000;
const local = (y, mo, d, h = 12, mi = 0) => new Date(y, mo - 1, d, h, mi, 0, 0).getTime();

test('totalWatts auto and manual', () => {
  assert.equal(C.totalWatts({ source: 'auto', manualW: 250, cpuW: 65, gpuW: 40, baselineW: 50 }), 155);
  assert.equal(C.totalWatts({ source: 'manual', manualW: 250, cpuW: 65, gpuW: 40, baselineW: 50 }), 250);
});

test('totalWatts rejects invalid numbers', () => {
  assert.equal(typeof C.totalWatts({ source: 'auto', manualW: 250, cpuW: NaN, gpuW: 40, baselineW: 50 }).error, 'string');
  assert.equal(typeof C.totalWatts({ source: 'manual', manualW: -1, cpuW: 0, gpuW: 0, baselineW: 50 }).error, 'string');
});

test('kwhFromSamples uses actual dt', () => {
  const kwh = C.kwhFromSamples([{ t: 0, w: 100 }, { t: 2000, w: 100 }, { t: 4000, w: 100 }]);
  assert.ok(Math.abs(kwh - 100 * 2000 * 2 / 3.6e9) < 1e-15);
});

test('70 W for one hour equals 0.07 kWh and Rp 101,13', () => {
  const kwh = C.kwhFromSamples([{ t: 0, w: 70 }, { t: 3600000, w: 70 }]);
  assert.equal(kwh, 0); // gap > 10s = 0
  const samples = [];
  for (let t = 0; t <= 3600000; t += 2000) samples.push({ t, w: 70 });
  const k = C.kwhFromSamples(samples);
  assert.ok(Math.abs(k - 0.07) < 1e-6);
  const s = C.summarize(samples, 1444.7, samples[samples.length - 1].t + 1);
  assert.ok(Math.abs(s.month.cost - 101.13) < 0.01);
});

test('kwhFromSamples ignores gaps longer than 10s (sleep/app off)', () => {
  assert.equal(C.kwhFromSamples([{ t: 0, w: 100 }, { t: 60000, w: 100 }]), 0);
  const kwh = C.kwhFromSamples([{ t: 0, w: 100 }, { t: 9000, w: 100 }]);
  assert.ok(Math.abs(kwh - 100 * 9000 / 3.6e9) < 1e-15);
});

test('kwhFromSamples empty or single sample is 0', () => {
  assert.equal(C.kwhFromSamples([]), 0);
  assert.equal(C.kwhFromSamples([{ t: 5, w: 300 }]), 0);
});

test('summarize today/month kwh, cost, and today stats', () => {
  const now = local(2026, 12, 29, 15);
  const samples = [
    { t: local(2026, 12, 28, 10), w: 100 },
    { t: local(2026, 12, 28, 10, 0) + 2000, w: 120 },
    { t: local(2026, 12, 29, 9), w: 200 },
    { t: local(2026, 12, 29, 9, 0) + 2000, w: 400 },
  ];
  const s = C.summarize(samples, 1444.7, now);
  // tiap sampel menyumbang w_i * dt_i (dt ke sampel sebelumnya); sampel pertama tiap gap > 10s = 0
  const kwhDay = 400 * 2000 / 3.6e9;
  assert.ok(Math.abs(s.today.kwh - kwhDay) < 1e-15);
  assert.ok(Math.abs(s.today.cost - kwhDay * 1444.7) < 1e-12);
  assert.ok(Math.abs(s.month.kwh - (120 * 2000 + 400 * 2000) / 3.6e9) < 1e-15);
  assert.equal(s.todayStats.avgW, 300);
  assert.equal(s.todayStats.maxW, 400);
  assert.equal(s.todayStats.maxAt, local(2026, 12, 29, 9, 0) + 2000);
  assert.equal(s.todayStats.minW, 200);
  assert.equal(s.todayStats.minAt, local(2026, 12, 29, 9));
});

test('summarize empty day gives zeros', () => {
  const now = local(2026, 12, 29, 15);
  const s = C.summarize([{ t: local(2026, 12, 28, 10), w: 100 }, { t: local(2026, 12, 28, 10, 0) + 2000, w: 100 }], 1444.7, now);
  assert.equal(s.today.kwh, 0);
  assert.equal(s.today.cost, 0);
  assert.equal(s.todayStats.avgW, 0);
  assert.equal(s.todayStats.maxAt, null);
  assert.equal(s.todayStats.minAt, null);
});

test('historyByDay newest first with avg and max', () => {
  const samples = [
    { t: local(2026, 12, 28, 10), w: 100 },
    { t: local(2026, 12, 28, 10, 0) + 2000, w: 300 },
    { t: local(2026, 12, 29, 10), w: 200 },
    { t: local(2026, 12, 29, 10, 0) + 2000, w: 400 },
  ];
  const h = C.historyByDay(samples, 1000);
  assert.equal(h.length, 2);
  assert.equal(h[0].date, '2026-12-29');
  assert.equal(h[1].date, '2026-12-28');
  assert.equal(h[0].avgW, 300);
  assert.equal(h[0].maxW, 400);
  assert.ok(Math.abs(h[0].kwh - 400 * 2000 / 3.6e9) < 1e-15);
  assert.ok(Math.abs(h[0].cost - h[0].kwh * 1000) < 1e-12);
  assert.ok(Math.abs(h[1].kwh - 300 * 2000 / 3.6e9) < 1e-15);
  assert.equal(C.historyByDay(samples, 1000, 1).length, 1);
});

test('series24h keeps last 24 hours only', () => {
  const now = local(2026, 12, 29, 15);
  const out = C.series24h([
    { t: now - 25 * HOUR, w: 100 },
    { t: now - 2 * HOUR, w: 200 },
    { t: now - 1000, w: 300 },
  ], now);
  assert.equal(out.length, 2);
  assert.equal(out[0].w, 200);
  assert.equal(out[1].w, 300);
});

test('series7d has 168 hourly buckets with null gaps', () => {
  const now = local(2026, 12, 29, 15, 30);
  const top = new Date(now); top.setMinutes(0, 0, 0);
  const t0 = top.getTime();
  const out = C.series7d([
    { t: t0, w: 100 },
    { t: t0 + 60000, w: 300 },
    { t: t0 - 1 * HOUR, w: 200 },
  ], now);
  assert.equal(out.length, 168);
  assert.equal(out[167].t, t0);
  assert.equal(out[167].w, 200);
  assert.equal(out[166].t, t0 - HOUR);
  assert.equal(out[166].w, 200);
  let nonNull = out.filter((b) => b.w !== null);
  assert.equal(nonNull.length, 2);
  assert.equal(out[165].w, null);
});

test('formatting id-ID', () => {
  assert.equal(C.formatRupiah(104018.4), 'Rp 104.018,40');
  assert.equal(C.formatNumber(72), '72');
  assert.equal(C.formatNumber(2.4, 2), '2,40');
});
