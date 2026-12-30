const { app, BrowserWindow, Tray, Menu, ipcMain, nativeImage } = require('electron');
const path = require('node:path');
const Calc = require('./src/calc.js');
const { createStore } = require('./src/store.js');
const { createSensors } = require('./src/sensors.js');

app.setPath('userData', require('node:path').join(app.getPath('appData'), 'pc-power-monitor'));

const isAutoStart = process.argv.includes('--autostart');
let win = null;
let tray = null;
let store, config, sensors, samples = [], isQuitting = false, busy = false, sampleTimer = null;

function trayIcon() {
  const size = 16;
  const buf = Buffer.alloc(size * size * 4);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const i = (y * size + x) * 4;
      const center = x >= 4 && x < 12 && y >= 4 && y < 12;
      const v = center ? 0 : 17; // BGRA: merah di tengah, ink di tepi
      buf[i] = center ? 19 : v; buf[i + 1] = center ? 6 : v; buf[i + 2] = center ? 227 : v; buf[i + 3] = 255;
    }
  }
  return nativeImage.createFromBitmap(buf, { width: size, height: size });
}

function createWindow() {
  win = new BrowserWindow({
    width: 1100,
    height: 760,
    minWidth: 720,
    minHeight: 560,
    backgroundColor: '#F2EFE8',
    autoHideMenuBar: true,
    show: !isAutoStart,
    icon: path.join(__dirname, 'build', 'icon.ico'),
    title: 'PC Power Monitor',
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
    },
  });
  win.loadFile(path.join(__dirname, 'renderer', 'index.html'));
  win.on('close', (e) => {
    if (!isQuitting) { e.preventDefault(); win.hide(); }
  });
}

function createTray() {
  tray = new Tray(trayIcon());
  tray.setToolTip('PC Power Monitor');
  tray.setContextMenu(Menu.buildFromTemplate([
    { label: 'Tampilkan', click: () => { win.show(); win.focus(); } },
    { type: 'separator' },
    { label: 'Keluar', click: () => { isQuitting = true; app.quit(); } },
  ]));
  tray.on('click', () => { if (win.isVisible()) win.hide(); else { win.show(); win.focus(); } });
}

async function initSensors() {
  const next = createSensors({ tdpW: config.tdpW });
  await next.init();
  sensors = next;
}

async function poll() {
  if (busy) return;
  busy = true;
  try {
    const raw = await sensors.sample();
    const total = Calc.totalWatts({
      source: config.source,
      manualW: config.manualW,
      cpuW: raw.cpuW,
      gpuW: raw.gpuW,
      baselineW: config.baselineW,
    });
    if (typeof total !== 'number') return;
    const w = Math.round(total * 10) / 10;
    const manual = config.source === 'manual';
    const sample = {
      t: Date.now(),
      w,
      cpu: manual ? null : Math.round(raw.cpuW * 10) / 10,
      gpu: manual ? null : Math.round(raw.gpuW * 10) / 10,
    };
    store.appendSample(sample);
    samples.push(sample);
    const cutoff = sample.t - 90 * 86400000;
    while (samples.length && samples[0].t < cutoff) samples.shift();
    if (win && !win.isDestroyed()) win.webContents.send('sample', sample);
    if (tray) tray.setToolTip('PC: ' + w + ' W');
  } catch (e) {
    console.error('poll failed', e);
  } finally {
    busy = false;
  }
}

// Portable exe: process.execPath menunjuk folder temp hasil extract, jadi pakai path exe asli.
function autoStartTarget() {
  const exe = process.env.PORTABLE_EXECUTABLE_FILE || process.execPath;
  const args = app.isPackaged ? ['--autostart'] : [path.join(__dirname), '--autostart'];
  return { path: exe, args };
}

function registerIpc() {
  ipcMain.handle('config:get', () => config);
  ipcMain.handle('config:save', async (_e, cfg) => {
    try {
      const old = config;
      const saved = store.saveConfig(cfg);
      config = saved;
      if (old.tdpW !== config.tdpW) await initSensors();
      return { ok: true, config };
    } catch (e) {
      return { error: e.message };
    }
  });
  ipcMain.handle('summary:get', () => Calc.summarize(samples, config.tariff));
  ipcMain.handle('history:get', () => Calc.historyByDay(samples, config.tariff));
  ipcMain.handle('history:clear', () => {
    store.clearHistory();
    samples = [];
    return true;
  });
  ipcMain.handle('series:get', (_e, range) => range === '7d' ? Calc.series7d(samples) : Calc.series24h(samples));
  ipcMain.handle('meta:get', () => ({
    lhm: sensors ? sensors.lhm : false,
    source: config.source,
    manualW: config.manualW,
    now: Date.now(),
    version: app.getVersion(),
  }));
  ipcMain.handle('autostart:get', () => {
    const t = autoStartTarget();
    return app.getLoginItemSettings({ path: t.path, args: t.args }).openAtLogin;
  });
  ipcMain.handle('autostart:set', (_e, enabled) => {
    const t = autoStartTarget();
    app.setLoginItemSettings({ openAtLogin: !!enabled, path: t.path, args: t.args });
    return app.getLoginItemSettings({ path: t.path, args: t.args }).openAtLogin;
  });
}

if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on('second-instance', () => { if (win) { win.show(); win.focus(); } });

  app.whenReady().then(async () => {
    Menu.setApplicationMenu(null);
    store = createStore(app.getPath('userData'));
    config = store.loadConfig();
    store.pruneOlderThan(90);
    samples = store.readSamples();
    registerIpc();
    createWindow();
    createTray();
    await initSensors();
    await poll();
    sampleTimer = setInterval(poll, 2000);
  });

  app.on('before-quit', () => { isQuitting = true; if (sampleTimer) clearInterval(sampleTimer); });
  app.on('window-all-closed', () => { /* tetap hidup di tray */ });
}
