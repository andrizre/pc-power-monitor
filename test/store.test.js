const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const S = require('../src/store.js');

const tmp = () => fs.mkdtempSync(path.join(os.tmpdir(), 'pcpm-'));

test('appendSample + readSamples roundtrip', () => {
  const st = S.createStore(tmp());
  st.appendSample({ t: 1000, w: 120, cpu: 30, gpu: 40 });
  st.appendSample({ t: 3000, w: 125, cpu: null, gpu: null });
  const s = st.readSamples();
  assert.equal(s.length, 2);
  assert.deepEqual(s[0], { t: 1000, w: 120, cpu: 30, gpu: 40 });
  assert.equal(s[1].cpu, null);
});

test('readSamples skips corrupt lines and missing file is empty', () => {
  const dir = tmp();
  const st = S.createStore(dir);
  assert.deepEqual(st.readSamples(), []);
  fs.appendFileSync(path.join(dir, 'history.jsonl'), '{"t":1,"w":10}\nnot json\n{"t":2,"w":20}\n{"t":3,');
  const s = st.readSamples();
  assert.deepEqual(s, [{ t: 1, w: 10 }, { t: 2, w: 20 }]);
});

test('pruneOlderThan removes samples older than days', () => {
  const dir = tmp();
  const st = S.createStore(dir);
  const now = 100 * 86400000;
  st.appendSample({ t: now - 91 * 86400000, w: 1 });
  st.appendSample({ t: now - 10 * 86400000, w: 2 });
  st.pruneOlderThan(90, now);
  assert.deepEqual(st.readSamples().map((s) => s.w), [2]);
});

test('clearHistory empties file but keeps config', () => {
  const st = S.createStore(tmp());
  st.appendSample({ t: 1000, w: 120 });
  st.saveConfig({ tariff: 1352, baselineW: 50, tdpW: 65, source: 'auto', manualW: 200 });
  st.clearHistory();
  assert.deepEqual(st.readSamples(), []);
  assert.equal(st.loadConfig().tariff, 1352);
});

test('loadConfig defaults when missing', () => {
  const st = S.createStore(tmp());
  assert.deepEqual(st.loadConfig(), S.DEFAULT_CONFIG);
});

test('saveConfig validates and roundtrips', () => {
  const st = S.createStore(tmp());
  assert.throws(() => st.saveConfig({ ...S.DEFAULT_CONFIG, tariff: 0 }));
  assert.throws(() => st.saveConfig({ ...S.DEFAULT_CONFIG, baselineW: 5000 }));
  assert.throws(() => st.saveConfig({ ...S.DEFAULT_CONFIG, source: 'shelly' }));
  assert.throws(() => st.saveConfig({ ...S.DEFAULT_CONFIG, manualW: NaN }));
  const cfg = { tariff: 1352, baselineW: 60, tdpW: 65, source: 'manual', manualW: 250 };
  st.saveConfig(cfg);
  assert.deepEqual(st.loadConfig(), cfg);
});

test('loadConfig ignores invalid stored values', () => {
  const dir = tmp();
  fs.writeFileSync(path.join(dir, 'config.json'), JSON.stringify({ tariff: -5, baselineW: 70, source: 'manual' }));
  const st = S.createStore(dir);
  const c = st.loadConfig();
  assert.equal(c.tariff, S.DEFAULT_CONFIG.tariff);
  assert.equal(c.baselineW, 70);
  assert.equal(c.source, 'manual');
});
