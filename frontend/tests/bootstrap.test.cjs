const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');
const ts = require('typescript');

function bootFixture({ failFirstImport = false, delayImport = false, missingEntryPoint = false, installEntry } = {}) {
  let imports = 0;
  let boots = 0;
  let engineEvaluated = false;
  let release;
  const gate = delayImport ? new Promise((resolve) => { release = resolve; }) : undefined;
  const window = {
    location: { origin: 'http://127.0.0.1:3001', pathname: '/', search: '?choi', hash: '' },
    history: { replaceState() {} },
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    __ns_: {},
  };
  const context = vm.createContext({ window, console });
  const boot = () => {
    boots++;
    assert.equal(window.__ns_.Net.init(), true);
    assert.equal(window.__ns_.Net.online, true);
  };
  if (!missingEntryPoint) window.__ns_.bootEngine = boot;
  function compile(file) {
    return ts.transpileModule(fs.readFileSync(path.join(__dirname, '../src', file), 'utf8'), {
      compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
    }).outputText;
  }
  function evaluate(file) {
    const exports = {};
    const wrapper = vm.runInContext(`(function(exports, require) { ${compile(file)}\n})`, context);
    wrapper(exports, load);
    return exports;
  }
  function load(id) {
    if (id === '../config/runtimeConfig') return evaluate('config/runtimeConfig.ts');
    if (id === '../services/supabaseAuthClient') return evaluate('services/supabaseAuthClient.ts');
    if (id === './startupDiagnostics.js') return evaluate('engine/startupDiagnostics.js');
    assert.equal(id, './engineModules', 'engine modules must be behind the dynamic import boundary');
    imports++;
    if (failFirstImport && imports === 1) throw new Error('temporary chunk load failure');
    assert.equal(window.PNTT_RUNTIME_CONFIG.supabaseUrl, window.location.origin, 'config must exist at module evaluation time');
    assert.equal(typeof window.supabase.createClient, 'function', 'auth adapter must exist at module evaluation time');
    // Execute the real legacy Net module, which captures configuration during
    // evaluation; checking only call order would miss its offline fallback.
    if (!engineEvaluated) {
      context.__ns_ = window.__ns_;
      vm.runInContext(legacyModule('07_cutscenes_and_dao_animations.js', 452), context);
      assert.equal(window.__ns_.Net.url, window.location.origin);
      assert.equal(window.__ns_.Net.anonKey, window.PNTT_RUNTIME_CONFIG.supabaseAnonKey);
      installEntry?.(context, window);
      engineEvaluated = true;
    }
    return gate || {};
  }
  const api = evaluate('engine/bootGameEngine.ts');
  return { window, api, release, setBoot: () => { window.__ns_.bootEngine = boot; }, imports: () => imports, boots: () => boots };
}

test('engine evaluation waits for config/auth and concurrent startup boots online once', async () => {
  const fixture = bootFixture({ delayImport: true });
  assert.equal(fixture.imports(), 0, 'importing the bootstrap itself must not evaluate engine modules');
  const first = fixture.api.initializeTuTienGameEngine();
  const second = fixture.api.initializeTuTienGameEngine();
  assert.equal(first, second, 'concurrent callers share the same import and boot');
  await Promise.resolve();
  assert.equal(fixture.imports(), 1);
  assert.equal(fixture.boots(), 0);
  fixture.release();
  await first;
  await fixture.api.initializeTuTienGameEngine();
  assert.equal(fixture.boots(), 1);
  assert.equal(fixture.window.__ns_.Net.online, true);
});

test('first navigation creates the engine namespace before publishing startup diagnostics', async () => {
  const fixture = bootFixture({ installEntry(_context, window) {
    window.__ns_.bootEngine = () => {
      assert.equal(window.__ns_.Net.init(), true);
    };
  } });
  delete fixture.window.__ns_;
  await fixture.api.initializeTuTienGameEngine();
  assert.equal(fixture.imports(), 1);
  assert.equal(fixture.window.__ns_.Net.online, true);
  assert.equal(typeof fixture.window.__ns_.StartupPerformance.mark, 'function');
});

function legacyModule(file, number) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8');
  const start = source.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1, `real legacy module #${number} must exist`);
  const module = source.slice(start, source.indexOf('\n} catch (err)', start));
  const body = module.slice(module.indexOf('!function'));
  assert.ok(body.endsWith('\n') && body.includes('}(__ns_);'), `real legacy module #${number} must be complete`);
  return body;
}

function realEntryFixture({ failure, delayMap = false, gatewayConfigured = true, cloudError = false } = {}) {
  const calls = { init: {}, core: 0, auth: 0, subscriptions: 0, gateway: 0, map: 0, mapIds: [], terrain: 0, start: 0, raf: 0, cloud: 0, cloudStart: 0 };
  const intervals = new Map();
  const timeouts = new Map();
  const nodes = new Map();
  let nextTimer = 1;
  let releaseMap;
  let failed = false;
  let selectedMap = 'test-map';
  const pendingMap = delayMap ? new Promise((resolve) => { releaseMap = resolve; }) : null;
  const user = { id: 'bootstrap-user', email: 'bootstrap@example.test' };
  const fail = (stage) => {
    if (failure === stage && !failed) {
      failed = true;
      return Promise.reject(new Error(`${stage} unavailable`));
    }
    return null;
  };
  function node(id) {
    if (!nodes.has(id)) {
      const classes = new Set();
      nodes.set(id, {
        style: {}, textContent: '',
        classList: { add: (...values) => values.forEach((value) => classes.add(value)), remove: (...values) => values.forEach((value) => classes.delete(value)), contains: (value) => classes.has(value) },
      });
    }
    return nodes.get(id);
  }
  const fixture = bootFixture({ installEntry(context, window) {
    const n = window.__ns_;
    context.console = { info() {}, warn() {}, error() {} };
    context.document = { getElementById: node, addEventListener() {} };
    context.location = window.location;
    context.performance = { now: () => 1 };
    context.requestAnimationFrame = () => ++calls.raf;
    context.cancelAnimationFrame = () => {};
    context.setInterval = (callback) => { const id = nextTimer++; intervals.set(id, callback); return id; };
    context.clearInterval = (id) => intervals.delete(id);
    context.setTimeout = (callback) => { const id = nextTimer++; timeouts.set(id, callback); return id; };
    context.clearTimeout = (id) => timeouts.delete(id);
    n.CONFIG = { THEME_KEY: 'theme', STORAGE_KEY: 'character', PROGRESS_KEY: 'progress', NAME: 'Test', VERSION: '1' };
    n.Utils = { store: { get: (_key, value) => value } };
    n.Skills = {};
    n.Palette = { setWorldTheme() {} };
    n.Tileset = { build() {} };
    n.LoadingScreen = { visible: true, init() { calls.init.LoadingScreen = (calls.init.LoadingScreen || 0) + 1; }, show() { this.visible = true; }, hide() { this.visible = false; }, phase: () => () => {}, fail(message) { this.error = message; }, setNotice() {}, setDetail() {} };
    for (const name of ['Audio', 'UIScale', 'Renderer', 'Input', 'HUD', 'TouchUI', 'SkillBook', 'GachaUI', 'HopUI', 'ThanBinhUI', 'BiTichLuc', 'WorldMap', 'Hotbar', 'TalismanBar', 'FormationUI', 'QuickSlots', 'DownedUI', 'Chat', 'DaiHoiUI', 'TongMonChienUI', 'ChienTruongUI', 'TamLoUI', 'InspectUI', 'AuthUI']) {
      n[name] = { init() { calls.init[name] = (calls.init[name] || 0) + 1; } };
    }
    n.Audio.bindUI = () => { calls.init['Audio.bindUI'] = (calls.init['Audio.bindUI'] || 0) + 1; };
    n.Input.resetAll = () => {};
    n.AuthUI.show = () => { n.Auth.user = user; return Promise.resolve(true); };
    n.Assets = {
      loadCore() { calls.core++; return fail('assets') || Promise.resolve(); },
      ensureMap(map) { calls.map++; calls.mapIds.push(map.id); return fail('map') || pendingMap || Promise.resolve(); },
      idle() {},
    };
    n.SceneWorld = { startMapData: () => ({ id: selectedMap, name: 'Test map' }), nuongNenDau() { calls.terrain++; return fail('terrain') || Promise.resolve(); } };
    n.SceneCharCreate = {};
    n.Gateway = {
      connected: false, daChao: false, hasChar: true, configured: () => gatewayConfigured,
      login() {
        calls.gateway++;
        const rejected = fail('gateway');
        if (rejected) return rejected;
        if (failure === 'gateway-empty' && !failed) { failed = true; return Promise.resolve(null); }
        this.connected = true; this.daChao = true;
        return Promise.resolve({ hasChar: true });
      },
      biChan: () => failure === 'gateway-empty' && failed && calls.gateway === 1 ? { msg: 'gateway refused login' } : null,
    };
    n.CloudSave = { pull() { calls.cloud++; return Promise.resolve(cloudError && calls.cloud === 1 ? { error: 'cloud unavailable' } : { found: true }); }, start() { calls.cloudStart++; } };
    // Exercise the actual auth initializer too: it must rethrow a failed session
    // restore without registering another auth listener when the user retries.
    n.Net.client = { auth: {
      onAuthStateChange() { calls.subscriptions++; },
      getSession() { calls.auth++; return fail('auth') || Promise.resolve({ data: { session: { user } } }); },
    } };
    n.Net.online = true;
    vm.runInContext(legacyModule('07_cutscenes_and_dao_animations.js', 453), context);
    vm.runInContext(legacyModule('10_scenes_and_game_bootstrap.js', 549), context);
    const startGame = n.Game.start;
    const initializeGame = n.Game.init;
    n.Game.init = () => { calls.init.Game = (calls.init.Game || 0) + 1; return initializeGame(); };
    n.Game.start = () => { calls.start++; return startGame(); };
    vm.runInContext(legacyModule('10_scenes_and_game_bootstrap.js', 550), context);
  } });
  return { ...fixture, calls, intervals, timeouts, nodes, releaseMap, node,
    selectMap: (map) => { selectedMap = map; } };
}

test('the real entry rejects asset failure and retries without repeating setup', async () => {
  const fixture = realEntryFixture({ failure: 'assets' });
  await assert.rejects(fixture.api.initializeTuTienGameEngine(), /assets unavailable/);
  assert.equal(fixture.calls.start, 0, 'the loop must wait for core assets');
  await fixture.api.initializeTuTienGameEngine();
  assert.equal(fixture.calls.core, 2);
  assert.equal(fixture.calls.auth, 1);
  assert.equal(fixture.calls.gateway, 1);
  assert.equal(fixture.calls.start, 1);
  assert.equal(fixture.calls.raf, 1);
  assert.ok(Object.values(fixture.calls.init).every((count) => count === 1), 'completed initializers must run once');
  await fixture.api.initializeTuTienGameEngine();
  assert.equal(fixture.calls.start, 1);
});

for (const stage of ['auth', 'gateway', 'gateway-empty', 'map', 'terrain']) {
  test(`the real entry propagates ${stage} failure and resumes safely on retry`, async () => {
    const fixture = realEntryFixture({ failure: stage });
    await assert.rejects(fixture.api.initializeTuTienGameEngine(), stage === 'gateway-empty' ? /gateway refused login/ : new RegExp(`${stage} unavailable`));
    assert.equal(fixture.intervals.size, 0, 'failed entry must clear the gateway waiting interval');
    await fixture.api.initializeTuTienGameEngine();
    assert.equal(fixture.calls.core, 1, 'a later failure must not reload completed core assets');
    assert.equal(fixture.calls.start, 1);
    assert.equal(fixture.calls.raf, 1, 'retry must not create a second animation loop');
    assert.equal(fixture.calls.subscriptions, 1, 'retry must not duplicate the auth subscription');
    assert.equal(fixture.calls.auth, stage === 'auth' ? 2 : 1);
    assert.equal(fixture.calls.gateway, stage.startsWith('gateway') ? 2 : 1, 'a successful connection must survive a map retry');
    assert.ok(Object.values(fixture.calls.init).every((count) => count === 1));
    assert.equal(fixture.intervals.size, 0);
    assert.equal(fixture.window.__ns_.Game.scene, fixture.window.__ns_.SceneWorld);
  });
}

test('the real entry remains pending until the initial map and terrain are ready', async () => {
  const fixture = realEntryFixture({ delayMap: true });
  let resolved = false;
  const startup = fixture.api.initializeTuTienGameEngine().then(() => { resolved = true; });
  for (let step = 0; step < 30 && fixture.calls.map === 0; step++) await Promise.resolve();
  assert.equal(fixture.calls.map, 1);
  assert.equal(resolved, false);
  assert.equal(fixture.window.__ns_.Game.scene, null);
  fixture.releaseMap();
  await startup;
  assert.equal(fixture.calls.terrain, 1);
  assert.equal(fixture.window.__ns_.Game.scene, fixture.window.__ns_.SceneWorld);
});

test('a server destination changed during startup is fully loaded before entering the world', async () => {
  const fixture = realEntryFixture({ delayMap: true });
  const startup = fixture.api.initializeTuTienGameEngine();
  for (let step = 0; step < 30 && fixture.calls.map === 0; step++) await Promise.resolve();
  assert.deepEqual(fixture.calls.mapIds, ['test-map']);
  fixture.selectMap('new-server-map');
  fixture.releaseMap();
  await startup;
  assert.deepEqual(fixture.calls.mapIds, ['test-map', 'new-server-map']);
  assert.equal(fixture.calls.terrain, 2);
  assert.equal(fixture.window.__ns_.Game.scene, fixture.window.__ns_.SceneWorld);
  assert.equal(fixture.calls.start, 1, 'map changes must not start another animation loop');
});

test('cloud character failures reach retry before starting background saves', async () => {
  const fixture = realEntryFixture({ gatewayConfigured: false, cloudError: true });
  await assert.rejects(fixture.api.initializeTuTienGameEngine(), /cloud unavailable/);
  assert.equal(fixture.calls.cloudStart, 0);
  await fixture.api.initializeTuTienGameEngine();
  assert.equal(fixture.calls.cloud, 2);
  assert.equal(fixture.calls.cloudStart, 1);
  assert.equal(fixture.calls.start, 1);
});

test('loading retry cancels a stale fade timer and clears the failed state', async () => {
  const fixture = realEntryFixture();
  await fixture.api.initializeTuTienGameEngine();
  const context = vm.createContext({
    __ns_: {}, document: { getElementById: fixture.node },
    requestAnimationFrame: () => 1, cancelAnimationFrame() {},
    setInterval: () => 1, clearInterval() {},
    setTimeout: (callback) => { fixture.timeouts.set(100, callback); return 100; },
    clearTimeout: (id) => fixture.timeouts.delete(id),
  });
  vm.runInContext(legacyModule('07_cutscenes_and_dao_animations.js', 459), context);
  const loading = context.__ns_.LoadingScreen;
  loading.init();
  loading.hide();
  assert.equal(fixture.timeouts.has(100), true);
  loading.show();
  loading.fail('asset failed');
  loading.show('trying again');
  assert.equal(fixture.timeouts.has(100), false);
  assert.equal(fixture.node('loading').classList.contains('hidden'), false);
  assert.equal(fixture.node('loading').classList.contains('failed'), false);
  assert.equal(loading.debugState().target, 0);
});

test('a failed module load rejects and can be retried without marking the game booted', async () => {
  const fixture = bootFixture({ failFirstImport: true });
  await assert.rejects(fixture.api.initializeTuTienGameEngine(), /temporary chunk load failure/);
  assert.equal(fixture.boots(), 0);
  await fixture.api.initializeTuTienGameEngine();
  assert.equal(fixture.imports(), 2);
  assert.equal(fixture.boots(), 1);
});

test('a missing boot entry point reaches the caller and does not prevent retry', async () => {
  const fixture = bootFixture({ missingEntryPoint: true });
  await assert.rejects(fixture.api.initializeTuTienGameEngine(), /bộ khởi động/);
  fixture.setBoot();
  await fixture.api.initializeTuTienGameEngine();
  assert.equal(fixture.boots(), 1);
});
