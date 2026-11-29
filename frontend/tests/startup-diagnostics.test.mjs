import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import { createStartupDiagnostics } from '../src/engine/startupDiagnostics.js';

function fixture(options = {}) {
  let at = 10, entries = [], callback, disconnected = 0;
  const marks = [];
  class Observer {
    static supportedEntryTypes = ['longtask'];
    constructor(fn) { callback = fn; }
    observe() {}
    takeRecords() { return [{ duration: 70 }]; }
    disconnect() { disconnected++; }
  }
  const runtime = { performance: { now: () => at, mark: name => marks.push(name), getEntriesByType: () => entries }, PerformanceObserver: Observer };
  return { metrics: createStartupDiagnostics('audit', runtime, options), marks,
    at(value) { at = value; }, resources(value) { entries = value; },
    tasks(value) { callback({ getEntries: () => value }); }, disconnected: () => disconnected };
}

test('first playable captures phase and reported resource totals once without retaining resource URLs', () => {
  const f = fixture();
  f.metrics.mark('engine-import-start');
  f.at(60); f.metrics.mark('engine-imported');
  f.at(100); f.metrics.mark('world-requested');
  f.resources([
    { name: '/app.js?private', startTime: 0, responseEnd: 50, transferSize: 100, encodedBodySize: 80, decodedBodySize: 300 },
    { name: '/art.webp', startTime: 70, responseEnd: 150, transferSize: 0, encodedBodySize: 40, decodedBodySize: 80 },
    { name: '/later.js', startTime: 180, responseEnd: 250, transferSize: 999 },
  ]);
  f.at(160); assert.equal(f.metrics.mark('first-playable'), true);
  const report = f.metrics.snapshot();
  assert.equal(report.engineImportMs, 50);
  assert.equal(report.worldRequestToFrameMs, 60);
  assert.equal(report.navigationToFirstWorldMs, 160);
  assert.deepEqual(report.resourceTiming, { reportedEntries: 2, transferBytes: 100, encodedBodyBytes: 120, decodedBodyBytes: 380, unreportedTransferEntries: 1 });
  assert.equal(JSON.stringify(report).includes('private'), false);
  f.at(1000); f.resources([]);
  assert.equal(f.metrics.mark('first-playable'), false);
  assert.deepEqual(f.metrics.snapshot(), report, 'later travel and requests cannot replace startup evidence');
});

test('marks and reports stay bounded even after repeated map transitions or unknown phases', () => {
  const f = fixture();
  for (let index = 0; index < 1000; index++) {
    f.metrics.mark('world-requested');
    f.metrics.mark('first-playable');
    f.metrics.mark('untrusted-' + index);
  }
  assert.equal(f.marks.length, 3);
  const snapshot = f.metrics.snapshot();
  snapshot.stagesMs['world-requested'] = 9999;
  assert.notEqual(f.metrics.snapshot().stagesMs['world-requested'], 9999);
  assert.equal(snapshot.longTasks.enabled, false, 'normal play has no long-task observer');
});

test('optional profiling aggregates tasks and disconnects when the first world frame is presented', () => {
  const f = fixture({ observeLongTasks: true });
  f.tasks([{ duration: 50 }, { duration: 90 }]);
  f.metrics.mark('first-playable');
  assert.equal(f.disconnected(), 1);
  assert.deepEqual(f.metrics.snapshot().longTasks, { enabled: true, count: 3, totalMs: 210, maxMs: 90 });
  f.tasks([{ duration: 200 }]);
  assert.equal(f.metrics.snapshot().longTasks.count, 3);
});

test('unsupported or throwing performance APIs cannot break startup', () => {
  const metrics = createStartupDiagnostics('fallback', {});
  assert.doesNotThrow(() => metrics.mark('first-playable'));
  assert.equal(metrics.snapshot().completed, true);
  assert.equal(metrics.snapshot().resourceTiming.transferBytes, 0);
  const throwing = createStartupDiagnostics('fallback', { performance: { now: () => 1, mark() { throw Error(); }, getEntriesByType() { throw Error(); } } });
  assert.doesNotThrow(() => throwing.mark('first-playable'));
  assert.equal(throwing.snapshot().resourceTiming.reportedEntries, 0);
});

test('the real canvas loop reports first playable only after presenting the loaded world, once', () => {
  const source = readFileSync(new URL('../src/engine/10_scenes_and_game_bootstrap.js', import.meta.url), 'utf8');
  const start = source.indexOf('// Module #549:');
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  const frames = [], events = [];
  let at = 0;
  const metrics = createStartupDiagnostics('frame', { performance: { now: () => at } });
  const namespace = {
    SceneWorld: { update() {}, draw() {} }, LoadingScreen: { visible: true }, Input: { update() {} },
    Renderer: { ctx: {}, present() { events.push('present'); } },
    StartupPerformance: { mark(stage) { events.push(stage); metrics.mark(stage); } },
  };
  vm.runInNewContext(block.slice(block.indexOf('!function')), {
    __ns_: namespace, performance: { now: () => at }, requestAnimationFrame: callback => frames.push(callback),
  });
  namespace.Game.start();
  const frame = () => { at += 16; frames.shift()(at); };
  frame();
  namespace.Game.scene = namespace.SceneWorld;
  frame();
  assert.equal(metrics.snapshot().completed, false, 'a visible loading overlay is not a playable world');
  namespace.LoadingScreen.visible = false;
  frame();
  assert.equal(metrics.snapshot().completed, true);
  assert.deepEqual(events.slice(-2), ['present', 'first-playable']);
  for (let index = 0; index < 10; index++) frame();
  assert.equal(events.filter(event => event === 'first-playable').length, 1);
});
