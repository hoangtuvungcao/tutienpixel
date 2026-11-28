const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function assetFixture(bitmapGlobals = {}) {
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
  vm.runInNewContext(body, {
    __ns_: namespace, Image, setTimeout, clearTimeout,
    console: { info() {}, warn() {} }, ...bitmapGlobals,
  });
  const assets = namespace.Assets;
  assets.coreBundle = () => ['assets/objects/tree.png', 'assets/sprites/body/legacy.png'];
  assets.mapBundle = () => ['assets/objects/tree.png'];
  return { assets, requests, recover: () => { fail = false; } };
}

const flush = () => new Promise((resolve) => setImmediate(resolve));

async function bitmapFixture() {
  const decodes = [];
  class MockBitmap {
    constructor() { this.closeCalls = 0; }
    close() { this.closeCalls++; }
  }
  const fixture = assetFixture({
    ImageBitmap: MockBitmap,
    createImageBitmap(image) {
      let resolve, reject;
      const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
      decodes.push({ image, resolve, reject });
      return promise;
    },
  });
  const assetPath = 'assets/objects/tree.png';
  fixture.recover();
  await fixture.assets.load([assetPath]);
  return { ...fixture, assetPath, decodes, MockBitmap };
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

test('a decoded bitmap adopted by the asset cache stays open and is not decoded twice', async () => {
  const { assets, assetPath, decodes, MockBitmap } = await bitmapFixture();
  const image = assets.get(assetPath);
  const pending = assets.predecode([assetPath]);
  await flush();
  assert.equal(decodes.length, 1);
  assert.equal(decodes[0].image, image);
  assert.equal(assets.giaiMaDang, 1);
  assert.equal(assets.dangGiaiMa(assetPath), true);

  const bitmap = new MockBitmap();
  decodes[0].resolve(bitmap);
  await pending;
  assert.equal(assets.get(assetPath), bitmap);
  assert.equal(bitmap.closeCalls, 0, 'the cache owns the adopted bitmap');
  assert.equal(assets.giaiMaDang, 0);
  assert.equal(assets.dangGiaiMa(assetPath), false);

  await assets.predecode([assetPath]);
  assert.equal(decodes.length, 1, 'an existing ImageBitmap needs no second decode');
  assert.equal(bitmap.closeCalls, 0);
});

for (const invalidation of ['replacement', 'eviction']) {
  test(`a bitmap finishing after cache ${invalidation} is closed once without restoring stale content`, async () => {
    const { assets, assetPath, decodes, MockBitmap } = await bitmapFixture();
    const pending = assets.predecode([assetPath]);
    await flush();
    assert.equal(decodes.length, 1);

    const replacement = new MockBitmap();
    if (invalidation === 'replacement') assets.images[assetPath] = replacement;
    else assert.equal(assets.nhaNeuThua(assetPath), assets.bytesOf(assetPath));

    const discarded = new MockBitmap();
    decodes[0].resolve(discarded);
    await pending;
    assert.equal(discarded.closeCalls, 1, 'only the unused decode result is released');
    assert.equal(replacement.closeCalls, 0);
    if (invalidation === 'replacement') assert.equal(assets.get(assetPath), replacement);
    else {
      assert.equal(assets.get(assetPath), null);
      assert.equal(Object.hasOwn(assets.images, assetPath), false);
    }
    assert.equal(assets.giaiMaDang, 0);
    assert.equal(assets.dangGiaiMa(assetPath), false);
  });
}

test('concurrent predecode callers share one bitmap and one active-decode counter', async () => {
  const { assets, assetPath, decodes, MockBitmap, requests } = await bitmapFixture();
  const first = assets.predecode([assetPath, assetPath]);
  const second = assets.predecode([assetPath]);
  await flush();
  assert.equal(decodes.length, 1);
  assert.equal(assets.giaiMaDang, 1);
  assert.equal(requests.length, 1);

  const bitmap = new MockBitmap();
  decodes[0].resolve(bitmap);
  await Promise.all([first, second]);
  assert.equal(assets.get(assetPath), bitmap);
  assert.equal(bitmap.closeCalls, 0);
  assert.equal(assets.giaiMaDang, 0);
  assert.equal(assets.dangGiaiMa(assetPath), false);
});

test('a failed bitmap decoder clears its pending state and allows another decode', async () => {
  const { assets, assetPath, decodes, MockBitmap } = await bitmapFixture();
  const image = assets.get(assetPath);
  const failed = assets.predecode([assetPath]);
  await flush();
  decodes[0].reject(new Error('decode failed'));
  await failed;
  assert.equal(assets.get(assetPath), image, 'decoding failure keeps the loaded image usable');
  assert.equal(assets.giaiMaDang, 0);
  assert.equal(assets.dangGiaiMa(assetPath), false);

  const retried = assets.predecode([assetPath]);
  await flush();
  assert.equal(decodes.length, 2);
  assert.equal(assets.giaiMaDang, 1);
  const bitmap = new MockBitmap();
  decodes[1].resolve(bitmap);
  await retried;
  assert.equal(assets.get(assetPath), bitmap);
  assert.equal(bitmap.closeCalls, 0);
  assert.equal(assets.giaiMaDang, 0);
});

test('an unavailable bitmap release cannot reject a completed predecode or leak its pending state', async () => {
  const { assets, assetPath, decodes, MockBitmap } = await bitmapFixture();
  const pending = assets.predecode([assetPath]);
  await flush();
  assets.nhaNeuThua(assetPath);
  const discarded = new MockBitmap();
  discarded.close = function () {
    this.closeCalls++;
    throw new Error('release unavailable');
  };
  decodes[0].resolve(discarded);
  await pending;
  assert.equal(discarded.closeCalls, 1);
  assert.equal(assets.get(assetPath), null);
  assert.equal(assets.giaiMaDang, 0);
  assert.equal(assets.dangGiaiMa(assetPath), false);
});
