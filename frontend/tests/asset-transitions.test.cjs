const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function moduleBody(number) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
  const start = source.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1);
  const module = source.slice(start, source.indexOf('\n} catch (err)', start));
  return module.slice(module.indexOf('!function'));
}

function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}

const flush = () => new Promise((resolve) => setImmediate(resolve));
const quiet = { error() {}, warn() {} };

function element() {
  const classes = new Set();
  return {
    style: {}, dataset: {}, listeners: {}, value: '', textContent: '', width: 32, height: 64,
    classList: {
      add: (...values) => values.forEach((value) => classes.add(value)),
      remove: (...values) => values.forEach((value) => classes.delete(value)),
      contains: (value) => classes.has(value),
      toggle(value, force) { if (force) classes.add(value); else classes.delete(value); },
    },
    addEventListener(name, listener) { this.listeners[name] = listener; },
    setAttribute() {}, removeAttribute() {}, appendChild() {}, focus() {},
    querySelector: () => null, getContext: () => ({}),
  };
}

function creatorFixture({ prologue = false, delayedCreation = false } = {}) {
  const nodes = new Map();
  const node = (selector) => {
    if (!nodes.has(selector)) {
      const entry = element();
      entry.parentNode = { querySelector: () => element(), classList: entry.classList };
      nodes.set(selector, entry);
    }
    return nodes.get(selector);
  };
  const assets = [], bakes = [], scenes = [], creationCallbacks = [];
  let creations = 0, cancellations = 0, currentScene;
  const namespace = {
    CONFIG: { STORAGE_KEY: 'character', CHAR_H: 64 },
    Utils: { $: node, store: { get: () => ({ name: 'test' }), set() {} } },
    OPTIONS: { GENDERS: [], BO_TAN_THU: [], NAME_RULE: /^[a-z]{3,10}$/, NAME_HINT: 'name' },
    ITEMS: {}, SpriteFactory: {}, randomAppearance: () => ({ gender: 'male', outfit: 'test' }),
    Renderer: { zoom: 1 }, HUD: { hide() {} }, TouchUI: { setVisible() {} },
    LoadingScreen: { mapShow() {}, mapProgress() {}, mapHide() {} },
    Assets: { ensureMap(map, progress, required) {
      assert.equal(required, true, 'character creation must require its map assets');
      const request = deferred(); assets.push(request); return request.promise;
    } },
    SceneWorld: { startMapData: () => ({ id: 'village', name: 'Village' }), nuongNenDau() {
      const request = deferred(); bakes.push(request); return request.promise;
    } },
    Gateway: {
      connected: true,
      taoNhanVat(_cfg, success) {
        creations++;
        if (delayedCreation) creationCallbacks.push(success);
        else success();
      },
      huyTaoNhanVat() { cancellations++; },
    },
    Game: { changeScene(scene, options) {
      currentScene?.exit?.();
      currentScene = scene;
      scenes.push({ scene, options });
    } },
  };
  if (prologue) namespace.ScenePrologue = {};
  vm.runInNewContext(moduleBody(528), {
    __ns_: namespace, window: { addEventListener() {}, innerHeight: 770 },
    document: { createElement: element }, console: quiet,
  });
  namespace.SceneCharCreate.enter();
  currentScene = namespace.SceneCharCreate;
  return { namespace, assets, bakes, scenes, node, creations: () => creations,
    cancellations: () => cancellations, creationCallbacks,
    click: () => node('#btn-enter').listeners.click() };
}

test('new character waits for assets and terrain, and an asset retry never creates twice', async () => {
  const fixture = creatorFixture();
  fixture.click();
  fixture.click();
  assert.equal(fixture.assets.length, 1, 'an in-flight attempt cannot be submitted twice');
  assert.equal(fixture.creations(), 0);
  assert.equal(fixture.bakes.length, 0, 'terrain must use the successfully loaded images');
  fixture.assets[0].reject(new Error('Tải ảnh thất bại. Thử lại.'));
  await flush();
  assert.equal(fixture.scenes.length, 0);
  assert.equal(fixture.creations(), 0);
  assert.equal(fixture.node('#btn-enter').disabled, false);
  assert.match(fixture.node('#name-hint').textContent, /Tải ảnh thất bại/);

  fixture.click();
  fixture.assets[1].resolve([]);
  await flush();
  assert.equal(fixture.bakes.length, 1);
  assert.equal(fixture.creations(), 0);
  fixture.bakes[0].resolve();
  await flush();
  assert.equal(fixture.creations(), 1);
  assert.equal(fixture.scenes.length, 1);
  assert.equal(fixture.scenes[0].scene, fixture.namespace.SceneWorld);
});

test('creation still plays its prologue after loading and commits only when it completes', async () => {
  const fixture = creatorFixture({ prologue: true });
  fixture.click();
  fixture.assets[0].resolve([]);
  await flush();
  fixture.bakes[0].resolve();
  await flush();
  assert.equal(fixture.creations(), 1);
  assert.equal(fixture.scenes.length, 1);
  assert.equal(fixture.scenes[0].scene, fixture.namespace.ScenePrologue);
  fixture.scenes[0].options.onDone();
  assert.equal(fixture.scenes.length, 2);
  assert.equal(fixture.scenes[1].scene, fixture.namespace.SceneWorld);
  assert.equal(fixture.cancellations(), 0, 'normal prologue handoff must preserve its completion');
});

for (const phase of ['assets', 'terrain', 'server']) {
  test(`leaving character creation during ${phase} cancels stale work and scene callbacks`, async () => {
    const fixture = creatorFixture({ delayedCreation: true });
    fixture.click();
    if (phase !== 'assets') {
      fixture.assets[0].resolve([]);
      await flush();
    }
    if (phase === 'server') {
      fixture.bakes[0].resolve();
      await flush();
      assert.equal(fixture.creations(), 1);
    }
    fixture.namespace.SceneCharCreate.exit();
    assert.equal(fixture.cancellations(), 1);
    if (phase === 'assets') fixture.assets[0].resolve([]);
    if (phase === 'terrain') fixture.bakes[0].resolve();
    if (phase === 'server') fixture.creationCallbacks[0]();
    await flush();
    assert.equal(fixture.scenes.length, 0, 'an abandoned creation cannot change scenes later');
    assert.equal(fixture.creations(), phase === 'server' ? 1 : 0);
    fixture.namespace.SceneCharCreate.enter();
    fixture.click();
    assert.equal(fixture.assets.length, 2, 'reopening creation starts a fresh attempt');
  });
}

function worldFixture() {
  const requests = [], dialogs = [], commits = [];
  const fade = element();
  const namespace = {
    CONFIG: { TILE: 32, PLAYER: { SPELL_GAP: 1 } }, Pixel: { MAP_FONT: 'sans-serif' },
    Utils: { store: { get: (_key, value) => value } }, SpriteFactory: {}, Loot: { PICK_R: 32 },
    MapData: { get: (id) => ({ id, name: id, spawn: { tx: 1, ty: 1 } }) },
    Audio: { play() {} }, LoadingScreen: { mapShow() {}, mapHide() {}, mapProgress() {} },
    Assets: { ensureMap(map, progress, required) {
      assert.equal(required, true, 'map transitions must require their map assets');
      const request = deferred(); requests.push(request); return request.promise;
    }, pinMap() {}, idle() {} },
    HUD: { openDialog(title, message, options) { dialogs.push({ title, message, options }); }, closeDialog() {}, setCaption() {}, bind() {} },
    TileMap: { load(data) { commits.push(data.id); return { data, pxWidth: 1000, pxHeight: 1000 }; } },
    Gateway: { connected: true, ready: true, reset() {}, buildMobs() {} },
    VFX: { clear() {}, spawnText() {} }, Skills: { reset() {} }, Targeting: { clear() {} },
    Game: { time: 1 }, Farm: { syncProps() {} }, Quest: { seedTaskInfo: () => null },
    Camera: { snapTo() {} }, Renderer: { w: 440, h: 260 },
  };
  vm.runInNewContext(moduleBody(531), {
    __ns_: namespace, window: {}, document: { getElementById: () => fade }, console: quiet,
    setTimeout: (callback) => { queueMicrotask(callback); return 1; },
    requestAnimationFrame: (callback) => callback(),
  });
  const world = namespace.SceneWorld;
  world.nenVeTay = () => [];
  world.applyMach = () => {};
  world.player = { x: 10, y: 20, stop() {} };
  world.map = { data: { id: 'old-map' } };
  return { world, namespace, requests, dialogs, commits, fade };
}

test('a failed map transition keeps the old world and retries the same server destination', async () => {
  const fixture = worldFixture();
  fixture.world.enterServerMap({ mapId: 'new-map', x: 80, y: 90, dir: 2 });
  fixture.requests[0].reject(new Error('Tải ảnh thất bại'));
  await flush();
  assert.deepEqual(fixture.commits, []);
  assert.equal(fixture.world.map.data.id, 'old-map');
  assert.equal(fixture.world.transitioning, true, 'the old map must remain paused after the server transferred');
  assert.equal(fixture.fade.classList.contains('on'), false);
  assert.equal(fixture.dialogs.length, 1);
  assert.match(fixture.dialogs[0].message, /Tải ảnh thất bại/);
  fixture.dialogs[0].options.onAction();
  fixture.requests[1].resolve([]);
  await flush();
  assert.deepEqual(fixture.commits, ['new-map']);
  assert.equal(fixture.world.map.data.id, 'new-map');
  assert.equal(fixture.world.player.x, 80);
  assert.equal(fixture.world.player.y, 90);
  assert.equal(fixture.world.player.dir, 2);
  assert.equal(fixture.world.transitioning, false);
});

test('returning to the displayed server map cancels a failed destination and its retry', async () => {
  const fixture = worldFixture();
  fixture.world.enterServerMap({ mapId: 'new-map', x: 80, y: 90, dir: 2 });
  fixture.requests[0].reject(new Error('Tải ảnh thất bại'));
  await flush();
  assert.equal(fixture.world.transitioning, true);
  fixture.namespace.Gateway.teleported = () => {};
  fixture.world.enterServerMap({ mapId: 'old-map', x: 12, y: 24, dir: 1 });
  assert.equal(fixture.world.transitioning, false);
  assert.equal(fixture.world.player.x, 12);
  assert.equal(fixture.world.player.y, 24);
  fixture.dialogs[0].options.onAction();
  assert.equal(fixture.requests.length, 1, 'a superseded retry cannot transfer back to the stale destination');
});

test('an obsolete map failure cannot overwrite a newer destination or offer a stale retry', async () => {
  const fixture = worldFixture();
  fixture.world.enterServerMap({ mapId: 'first-map', x: 30, y: 40 });
  fixture.world.enterServerMap({ mapId: 'second-map', x: 80, y: 90 });
  fixture.requests[0].reject(new Error('obsolete failure'));
  await flush();
  assert.equal(fixture.dialogs.length, 0);
  assert.equal(fixture.world.transitioning, true);
  fixture.requests[1].resolve([]);
  await flush();
  assert.deepEqual(fixture.commits, ['second-map']);
});

function sceneFixture() {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/10_scenes_and_game_bootstrap.js'), 'utf8');
  const start = source.indexOf('// Module #549:');
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  const timers = new Map(), frames = [], fade = element(), namespace = { Input: { resetAll() {} } };
  let timer = 0;
  vm.runInNewContext(block.slice(block.indexOf('!function')), {
    __ns_: namespace, document: { getElementById: () => fade },
    setTimeout: (callback) => { timers.set(++timer, callback); return timer; },
    clearTimeout: (id) => timers.delete(id), requestAnimationFrame: (callback) => frames.push(callback),
  });
  namespace.Game.init();
  const runTimer = () => {
    const [id, callback] = timers.entries().next().value;
    timers.delete(id);
    callback();
  };
  return { game: namespace.Game, fade, timers, frames, runTimer };
}

test('an immediate scene selection supersedes an outstanding fade and its late timer', () => {
  const fixture = sceneFixture(), entered = [];
  fixture.game.changeScene({ enter: () => entered.push('obsolete') });
  const oldTimer = fixture.timers.values().next().value;
  fixture.game.changeScene({ enter: () => entered.push('latest') }, null, true);
  assert.deepEqual(entered, ['latest']);
  assert.equal(fixture.timers.size, 0);
  assert.equal(fixture.fade.classList.contains('on'), false);
  oldTimer();
  assert.deepEqual(entered, ['latest'], 'a queued callback cannot restore an obsolete scene');
});

test('an older animation frame cannot uncover a newer scene transition', () => {
  const fixture = sceneFixture(), entered = [];
  fixture.game.changeScene({ enter: () => entered.push('first') });
  fixture.runTimer();
  fixture.frames.shift()();
  const oldFrame = fixture.frames.shift();
  fixture.game.changeScene({ enter: () => entered.push('cancelled') });
  fixture.game.changeScene({ enter: () => entered.push('latest') });
  oldFrame();
  assert.equal(fixture.fade.classList.contains('on'), true);
  assert.equal(fixture.timers.size, 1);
  fixture.runTimer();
  while (fixture.frames.length) fixture.frames.shift()();
  assert.deepEqual(entered, ['first', 'latest']);
  assert.equal(fixture.fade.classList.contains('on'), false);
});
