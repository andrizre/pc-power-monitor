const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('api', {
  onSample: (cb) => ipcRenderer.on('sample', (_e, sample) => cb(sample)),
  getConfig: () => ipcRenderer.invoke('config:get'),
  saveConfig: (cfg) => ipcRenderer.invoke('config:save', cfg),
  getSummary: () => ipcRenderer.invoke('summary:get'),
  getHistory: () => ipcRenderer.invoke('history:get'),
  clearHistory: () => ipcRenderer.invoke('history:clear'),
  getSeries: (range) => ipcRenderer.invoke('series:get', range),
  getMeta: () => ipcRenderer.invoke('meta:get'),
  getAutoStart: () => ipcRenderer.invoke('autostart:get'),
  setAutoStart: (enabled) => ipcRenderer.invoke('autostart:set', enabled),
});
