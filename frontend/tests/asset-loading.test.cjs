const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function assetFixture() {
  const requests = [];
  let fail = true;
  class Image {
    set src(value) {
      if (!value) return;
      requests.push(value);
      const failed = fail;
      queueMicrotask(() => {
        if (failed) this.onerror?.();
        else {
          this.width = this.naturalWidth = 32;
          this.height = this.naturalHeight = 32;
          this.onload?.();
        }
      });
    }
  }
  const namespace = {
    USE_EXTERNAL_ASSETS: true,
    ASSET_MANIFEST: { 'assets/objects/tree.png': 100, 'assets/sprites/novice/stale.png': 200 },
    ASSET_VERSIONS: { 'assets/objects/tree.png': 'original' },
  };
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/01_core_config_and_realms.js'), 'utf8');
  const start = source.indexOf('// Module #13:');
  const module = source.slice(start, source.indexOf('\n} catch (err)', start));
  const body = module.slice(module.indexOf('!function'));
  assert.ok(body.includes('s.loadImage') && body.endsWith('\n'));
  vm.runInNewContext(body, { __ns_: namespace, Image, setTimeout, clearTimeout, console: { info() {}, warn() {} } });
  const assets = namespace.Assets;
  assets.coreBundle = () => ['assets/objects/tree.png', 'assets/sprites/body/legacy.png'];
  assets.mapBundle = () => ['assets/objects/tree.png'];
  return { assets, requests, recover: () => { fail = false; } };
}

test('critical core failures reach retry and recovering clears the negative cache', async () => {
  const { assets, requests, recover } = assetFixture();
  await assert.rejects(assets.loadCore(), (error) => {
    assert.match(error.message, /Không tải được tài nguyên/);
    assert.deepEqual(Array.from(error.assetPaths), ['assets/objects/tree.png']);
    return true;
  });
  assert.equal(assets.ready, false);
  assert.deepEqual(requests, ['assets/objects/tree.png?v=original']);
  assert.equal(assets.missing.includes('assets/objects/tree.png'), true);
  recover();
  await assets.loadCore();
  assert.equal(assets.ready, true);
  assert.equal(requests.length, 2);
  assert.ok(assets.get('assets/objects/tree.png'));
  assert.equal(assets.missing.includes('assets/objects/tree.png'), false);
  assert.equal(assets.pending, 0);
});

test('entering a map waits for its real assets and safely retries failed downloads', async () => {
  const { assets, requests, recover } = assetFixture();
  await assert.rejects(assets.ensureMap({ id: 'village' }, null, true), /Không tải được tài nguyên/);
  recover();
  await assets.ensureMap({ id: 'village' }, null, true);
  assert.equal(requests.length, 2);
  assert.ok(assets.get('assets/objects/tree.png'));
  await assets.ensureMap({ id: 'village' }, null, true);
  assert.equal(requests.length, 2, 'already loaded assets must remain cached');
});

test('concurrent critical loads share network requests while stale metadata stays unrequested', async () => {
  const { assets, requests, recover } = assetFixture();
  const first = await Promise.allSettled([assets.loadCore(), assets.ensureMap({ id: 'village' }, null, true)]);
  assert.deepEqual(first.map((result) => result.status), ['rejected', 'rejected']);
  assert.equal(requests.length, 1);
  recover();
  await Promise.all([assets.loadCore(), assets.ensureMap({ id: 'village' }, null, true)]);
  assert.equal(requests.length, 2);
  assert.ok(requests.every((request) => !request.includes('/novice/') && !request.includes('/body/')));
  assert.equal(assets.debugState().pending, 0);
});
