const test = require('node:test');
const assert = require('node:assert/strict');
const S = require('../src/sensors.js');

test('parseNvidiaSmi', () => {
  assert.equal(S.parseNvidiaSmi('39.27\n'), 39.27);
  assert.equal(S.parseNvidiaSmi('[N/A]\n'), null);
  assert.equal(S.parseNvidiaSmi(''), null);
  assert.equal(S.parseNvidiaSmi('garbage'), null);
});

test('parseLhmPower', () => {
  assert.equal(S.parseLhmPower('123.45'), 123.45);
  assert.equal(S.parseLhmPower(''), null);
  assert.equal(S.parseLhmPower('n/a'), null);
});

test('cpuLoad from cpu time deltas', () => {
  const cpus = (user, idle) => [{ times: { user, nice: 0, sys: 0, irq: 0, idle } }];
  // prev total=100, cur total=200 -> delta 100; idle delta 50 -> load 0.5
  assert.equal(S.cpuLoad(cpus(100, 100), cpus(150, 150)), 0.5);
  assert.equal(S.cpuLoad(cpus(0, 0), cpus(0, 0)), 0);
  assert.equal(S.cpuLoad(null, cpus(10, 10)), 0);
});

test('estimateCpuW', () => {
  assert.equal(S.estimateCpuW(0.5, 65), 32.5);
  assert.equal(S.estimateCpuW(0, 65), 0);
  assert.equal(S.estimateCpuW(2, 65), 65);
});
