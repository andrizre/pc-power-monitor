const fs = require('node:fs');
const path = require('node:path');

const DEFAULT_CONFIG = { tariff: 1444.7, baselineW: 50, tdpW: 65, source: 'auto', manualW: 200 };

const LIMITS = {
  tariff: (v) => Number.isFinite(v) && v > 0,
  baselineW: (v) => Number.isFinite(v) && v >= 0 && v <= 1000,
  tdpW: (v) => Number.isFinite(v) && v >= 1 && v <= 500,
  manualW: (v) => Number.isFinite(v) && v >= 0 && v <= 5000,
  source: (v) => v === 'auto' || v === 'manual',
};

function validateConfig(cfg) {
  if (!cfg || typeof cfg !== 'object') return { error: 'Config tidak valid.' };
  const out = {};
  for (const key of Object.keys(LIMITS)) {
    if (!LIMITS[key](cfg[key])) {
      return { error: 'Nilai ' + key + ' tidak valid.' };
    }
    out[key] = key === 'source' ? cfg[key] : Number(cfg[key]);
  }
  return out;
}

function createStore(dir) {
  const histFile = path.join(dir, 'history.jsonl');
  const cfgFile = path.join(dir, 'config.json');

  function readSamples() {
    let text;
    try { text = fs.readFileSync(histFile, 'utf8'); } catch { return []; }
    const out = [];
    for (const line of text.split('\n')) {
      if (!line.trim()) continue;
      try {
        const s = JSON.parse(line);
        if (typeof s.t === 'number' && typeof s.w === 'number') out.push(s);
      } catch { /* skip corrupt line */ }
    }
    return out;
  }

  return {
    readSamples,
    appendSample(sample) {
      fs.mkdirSync(dir, { recursive: true });
      fs.appendFileSync(histFile, JSON.stringify(sample) + '\n');
    },
    clearHistory() {
      fs.mkdirSync(dir, { recursive: true });
      fs.writeFileSync(histFile, '');
    },
    pruneOlderThan(days, now = Date.now()) {
      const cutoff = now - days * 86400000;
      let samples;
      try { samples = readSamples(); } catch { return; }
      if (!samples.length) return;
      const kept = samples.filter((s) => s.t >= cutoff);
      if (kept.length === samples.length) return;
      fs.writeFileSync(histFile, kept.map((s) => JSON.stringify(s)).join('\n') + (kept.length ? '\n' : ''));
    },
    loadConfig() {
      let stored = {};
      try { stored = JSON.parse(fs.readFileSync(cfgFile, 'utf8')); } catch { /* default */ }
      const out = { ...DEFAULT_CONFIG };
      for (const key of Object.keys(LIMITS)) {
        if (stored && LIMITS[key](stored[key])) out[key] = key === 'source' ? stored[key] : Number(stored[key]);
      }
      return out;
    },
    saveConfig(cfg) {
      const valid = validateConfig(cfg);
      if (valid.error) throw new Error(valid.error);
      fs.mkdirSync(dir, { recursive: true });
      fs.writeFileSync(cfgFile, JSON.stringify(valid, null, 2));
      return valid;
    },
  };
}

module.exports = { DEFAULT_CONFIG, validateConfig, createStore };
