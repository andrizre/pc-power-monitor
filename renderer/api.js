// Jembatan ke backend Rust (Tauri): menggantikan preload Electron.
(function () {
  'use strict';
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  window.api = {
    getConfig: () => invoke('config_get'),
    saveConfig: (cfg) => invoke('config_save', { cfg }),
    getSummary: () => invoke('summary_get'),
    getHistory: () => invoke('history_get'),
    getSeries: (range) => invoke('series_get', { range }),
    getMeta: () => invoke('meta_get'),
    getAutoStart: () => invoke('autostart_get'),
    setAutoStart: (enabled) => invoke('autostart_set', { enabled }),
    clearHistory: () => invoke('history_clear'),
    setupLhm: () => invoke('lhm_setup'),
    onSample: (cb) => listen('sample', (e) => cb(e.payload)),
  };
})();
