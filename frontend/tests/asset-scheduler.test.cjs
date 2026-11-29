const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function fixture() {
  const requests = [];
  class Image {
    fetchPriority = 'auto';
    set src(path) { this.path = path; if (path) requests.push(this); }
  }
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/01_core_config_and_realms.js'), 'utf8');
  const start = source.indexOf('// Module #13:');
  const end = source.indexOf('\n} catch (err)', start);
  const block = source.slice(start, end);
  const namespace = { USE_EXTERNAL_ASSETS: true };
  vm.runInNewContext(block.slice(block.indexOf('!function')), {
    __ns_: namespace, Image, setTimeout: () => 1, clearTimeout() {}, console: { info() {}, warn() {} },
  });
  let completed = 0;
  return { assets: namespace.Assets, requests, finishAll() {
    while (completed < requests.length) {
      const image = requests[completed++];
      image.width = image.height = 32;
      image.onload();
    }
    assert.equal(namespace.Assets.pending, 0);
  } };
}

test('neighbor prefetch leaves slots for a new critical map instead of occupying the whole pool', async () => {
  const f = fixture();
  const promises = Array.from({ length: 20 }, (_, index) => f.assets.loadImage(`neighbor-${index}.png`, f.assets.PRIO.PREFETCH));
  assert.equal(f.requests.length, 2);
  const critical = f.assets.loadImage('current-map.png', f.assets.PRIO.CRITICAL);
  assert.equal(f.requests.length, 3, 'the critical map starts without waiting for background images');
  assert.equal(f.requests[2].path, 'current-map.png');
  assert.equal(f.requests[2].fetchPriority, 'high');
  f.finishAll();
  await Promise.all([...promises, critical]);
  assert.equal(f.requests.length, 21);
});

test('a queued prefetched image is immediately promoted and keeps both original waiters', async () => {
  const f = fixture();
  const promises = Array.from({ length: 4 }, (_, index) => f.assets.loadImage(`neighbor-${index}.png`, f.assets.PRIO.PREFETCH));
  const promoted = f.assets.loadImage('neighbor-3.png', f.assets.PRIO.CRITICAL);
  assert.equal(f.requests[2].path, 'neighbor-3.png');
  assert.equal(f.requests[2].fetchPriority, 'high');
  f.finishAll();
  const loaded = await Promise.all([...promises, promoted]);
  assert.equal(loaded[3], loaded[4], 'promotion shares one network image');
  assert.equal(f.requests.filter(image => image.path === 'neighbor-3.png').length, 1);
});

test('normal and critical assets retain the full six-download budget', async () => {
  const f = fixture();
  const promises = Array.from({ length: 12 }, (_, index) => f.assets.loadImage(`active-${index}.png`, f.assets.PRIO.NORMAL));
  assert.equal(f.requests.length, 6);
  f.finishAll();
  await Promise.all(promises);
  assert.equal(f.requests.length, 12);
});
