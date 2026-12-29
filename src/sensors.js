const os = require('node:os');
const { execFile } = require('node:child_process');

const NVIDIA_ARGS = ['--query-gpu=power.draw', '--format=csv,noheader,nounits'];
const LHM_PS = "Get-CimInstance -Namespace root/LibreHardwareMonitor -ClassName Sensor -ErrorAction Stop | Where-Object { $_.SensorType -eq 'Power' -and $_.Name -eq 'CPU Package' } | Select-Object -First 1 -ExpandProperty Value";
const NUM_RE = /^-?\d+(\.\d+)?$/;

function parseNumber(out) {
  const first = String(out || '').trim().split(/\r?\n/)[0].trim();
  if (!NUM_RE.test(first)) return null;
  const n = Number(first);
  return Number.isFinite(n) ? n : null;
}
function parseNvidiaSmi(out) { return parseNumber(out); }
function parseLhmPower(out) { return parseNumber(out); }

function cpuLoad(prev, cur) {
  if (!prev || !cur || !prev.length || prev.length !== cur.length) return 0;
  let idleDelta = 0, totalDelta = 0;
  for (let i = 0; i < prev.length; i++) {
    const p = prev[i].times, c = cur[i].times;
    const pTotal = p.user + p.nice + p.sys + p.irq + p.idle;
    const cTotal = c.user + c.nice + c.sys + c.irq + c.idle;
    totalDelta += cTotal - pTotal;
    idleDelta += c.idle - p.idle;
  }
  if (totalDelta <= 0) return 0;
  const load = 1 - idleDelta / totalDelta;
  return Math.min(1, Math.max(0, load));
}

function estimateCpuW(load, tdpW) {
  return Math.min(1, Math.max(0, load)) * tdpW;
}

function run(cmd, args, timeout) {
  return new Promise((resolve) => {
    execFile(cmd, args, { timeout, windowsHide: true }, (err, stdout) => {
      resolve(err ? null : String(stdout));
    });
  });
}

function createSensors({ tdpW } = {}) {
  let useLhm = false;
  let prevCpus = null;

  async function readLhm() {
    const out = await run('powershell', ['-NoProfile', '-NonInteractive', '-Command', LHM_PS], 2500);
    return out === null ? null : parseLhmPower(out);
  }

  return {
    async init() {
      const v = await readLhm();
      useLhm = v !== null;
      prevCpus = os.cpus();
      return { lhm: useLhm };
    },
    get lhm() { return useLhm; },
    async sample() {
      const gpuRaw = await run('nvidia-smi', NVIDIA_ARGS, 1500);
      const gpuW = gpuRaw === null ? 0 : (parseNvidiaSmi(gpuRaw) || 0);
      let cpuW = 0;
      let lhm = false;
      if (useLhm) {
        const v = await readLhm();
        if (v !== null) { cpuW = Math.max(0, v); lhm = true; }
      }
      if (!lhm) {
        const cur = os.cpus();
        const load = cpuLoad(prevCpus, cur);
        prevCpus = cur;
        cpuW = estimateCpuW(load, tdpW || 65);
      }
      return { cpuW, gpuW, lhm };
    },
  };
}

module.exports = { parseNvidiaSmi, parseLhmPower, cpuLoad, estimateCpuW, createSensors };
