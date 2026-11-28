import test from 'node:test';
import http from 'node:http';
import assert from 'node:assert/strict';
import { mkdtemp, writeFile, rm } from 'node:fs/promises';
import { writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fetchLabRequest, Histogram, choosePveIntent, eligibleEnemy, parseOptions, sampleCgroup, stageVerdict, summarizeResources, validateAccountCache, validateLabUrl } from './load-test-lib.mjs';
import { Player, freshMetrics, run } from './load-test.mjs';

const goodStage = () => ({ ready: 100, target: 100, dropped: 0, serverErrors: 0, parseErrors: 0, stalledClients: 0,
  pingRtt: { count: 100, p95: 50 }, snapshotGap: { count: 100, p95: 110 }, minClientSnapshotHz: 9.9,
  eventLoopLag: { p95: 5 }, driverCpuCores: .3, pingsSent: 6000, pongs: 6000,
  clientPings: Array.from({ length: 100 }, (_, client) => ({ client, sent: 60, pongs: 60, pending: 0, oldestPendingMs: 0, maxPendingAgeMs: 0 })),
  workload: { initialMapResidenceFraction: 1, downedClientFraction: 0 } });

async function cgroupFixture(t) {
  const path = await mkdtemp(join(tmpdir(), 'pixel-harness-cgroup-'));
  t.after(() => rm(path, { recursive: true, force: true }));
  const files = { 'memory.current': '104857600', 'memory.max': '1879048192', 'memory.peak': '115343360',
    'cpu.stat': 'usage_usec 1000000\nnr_periods 100\nnr_throttled 1\nthrottled_usec 100',
    'memory.events': 'low 0\nhigh 0\nmax 0\noom 0\noom_kill 0', 'cpu.max': '200000 100000' };
  await Promise.all(Object.entries(files).map(([name, value]) => writeFile(join(path, name), value)));
  return path;
}

test('lab safety rejects live/development origins and missing acknowledgement', () => {
  assert.equal(validateLabUrl('http://127.0.0.1:3181', 'disposable'), 'http://127.0.0.1:3181');
  assert.equal(validateLabUrl('http://127.0.0.1:3182', 'disposable', '3182'), 'http://127.0.0.1:3182');
  for (const url of ['https://example.com:3181', 'http://127.0.0.1:3001', 'http://127.0.0.1:3101', 'http://127.0.0.1:5173', 'http://localhost:3181', 'http://127.0.0.1:3181/path', 'http://user@127.0.0.1:3181']) assert.throws(() => validateLabUrl(url, 'disposable'));
  assert.throws(() => validateLabUrl('http://127.0.0.1:3182', 'disposable'));
  assert.throws(() => validateLabUrl('http://127.0.0.1:3181', 'yes'));
});

test('readiness and signup redirects cannot escape the lab origin', async (t) => {
  let redirectHits = 0;
  const external = http.createServer((request, response) => { redirectHits++; response.end('redirect reached'); });
  await new Promise((resolve) => external.listen(0, '127.0.0.1', resolve));
  const externalOrigin = `http://127.0.0.1:${external.address().port}`;
  t.after(() => {
    external.closeAllConnections();
    return new Promise((resolve) => external.close(resolve));
  });

  const source = http.createServer((request, response) => {
    if (request.url === '/ready') {
      response.writeHead(302, { Location: `${externalOrigin}/health` }).end();
    } else {
      request.resume();
      response.writeHead(307, { Location: `${externalOrigin}/signup` }).end();
    }
  });
  await new Promise((resolve) => source.listen(0, '127.0.0.1', resolve));
  t.after(() => {
    source.closeAllConnections();
    return new Promise((resolve) => source.close(resolve));
  });
  const origin = `http://127.0.0.1:${source.address().port}`;

  await assert.rejects(fetchLabRequest(origin, '/ready'), TypeError);
  await assert.rejects(fetchLabRequest(origin, '/auth/v1/signup', {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ password: 'lab-only-secret' })
  }), TypeError);
  assert.equal(redirectHits, 0, 'neither health nor signup redirect may reach a second origin');
});

test('stages and pacing reject invalid/unbounded inputs', () => {
  const base = ['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable'];
  assert.equal(parseOptions(base).rooms, 5, 'ordinary forest maps expose five native channels');
  assert.deepEqual(parseOptions([...base, '--stages', '50,200,800']).stages, [50, 200, 800]);
  for (const args of [['--stages', '200,100'], ['--stages', '0,10'], ['--stages', '4000'], ['--rooms', '1.5'], ['--duration', 'Infinity'], ['--move-hz', '100'], ['--combat', 'maybe']]) assert.throws(() => parseOptions([...base, ...args]));
});

test('ordinary PvE allowlist excludes strong story guards and dead targets', () => {
  const types = ['sau_truc', 'son_chuot'];
  const enemy = { id: 'ordinary-enemy', t: 'sau_truc', x: 100, y: 100, hp: 5 };
  assert.equal(eligibleEnemy(enemy, types), true);
  assert.equal(eligibleEnemy({ ...enemy, t: 'tieu_su', hp: 20000 }, types), false);
  assert.equal(eligibleEnemy({ ...enemy, t: 'kiep_tac', hp: 20000 }, types), false);
  assert.equal(eligibleEnemy({ ...enemy, hp: 0 }, types), false);
  assert.equal(eligibleEnemy({ ...enemy, d: true }, types), false);
  assert.equal(eligibleEnemy({ ...enemy, t: 'son_chuot' }, types), true);
});

test('bounded histogram reports nearest-rank percentiles without hiding stalls', () => {
  const histogram = new Histogram(); for (let i = 1; i <= 100; i++) histogram.add(i);
  assert.deepEqual([histogram.summary().p50, histogram.summary().p95, histogram.summary().p99], [50, 95, 99]);
  histogram.add(120000); assert.equal(histogram.summary().max, 120000); assert.equal(histogram.count, 101);
  assert.equal(new Histogram().summary().p95, null);
});

test('ordinary PvE movement escapes guard aggro and avoids chase lines across it', () => {
  const types = ['sau_truc', 'son_chuot'];
  const guard = { id: 'guard', t: 'tieu_su', x: 100, y: 0, hp: 20000, hm: 20000 };
  const escaped = choosePveIntent([guard, { id: 'bug', t: 'sau_truc', x: 120, y: 0, hp: 5 }], 0, 0, types);
  assert.equal(escaped.avoidingHazard, true); assert.ok(escaped.escape.x < 0); assert.equal(escaped.enemy, undefined);
  const blocked = { id: 'blocked-bug', t: 'sau_truc', x: 600, y: 0, hp: 5 };
  const safe = { id: 'safe-bug', t: 'sau_truc', x: 0, y: 650, hp: 5 };
  assert.equal(choosePveIntent([{ ...guard, x: 300 }, blocked, safe], 0, 0, types).enemy.id, 'safe-bug');
});

test('verdict fails disconnects, missing snapshots and driver saturation', () => {
  const good = goodStage();
  const thresholds = { maxRtt: 200, maxGap: 300 };
  assert.equal(stageVerdict(good, thresholds).pass, true);
  for (const change of [{ dropped: 1 }, { ready: 99 }, { minClientSnapshotHz: 0 }, { pingRtt: { count: 0 } }, { snapshotGap: { count: 1, p95: 900 } }, { driverCpuCores: .95 }, { snapshotApplyErrors: 1 }, { snapshotWaitingForResync: 1 }, { clientPings: [] }, { resources: { memoryEventsDelta: { oom_kill: 1 } } }]) assert.equal(stageVerdict({ ...good, ...change }, thresholds).pass, false);
  assert.equal(stageVerdict({ ...good, resources: { memoryEventsDelta: { oom_kill: 0 } } }, thresholds).pass, true);
  assert.equal(stageVerdict({ ...good, eventLoopLag: { p95: 80 } }, thresholds).generatorLimited, true);
  assert.equal(stageVerdict(good, { ...thresholds, combat: true }).pass, false);
  assert.equal(stageVerdict({ ...good, ownEnemyHits: 1 }, { ...thresholds, combat: true }).pass, true);
});

test('ping completion is checked per client at 95 percent with one actual in-flight allowance', () => {
  const thresholds = { maxRtt: 200, maxGap: 150 }, good = goodStage();
  const frozenMinority = good.clientPings.map((p, i) => i < 10 ? { ...p, pongs: 0, pending: 60, oldestPendingMs: 60000, maxPendingAgeMs: 60000 } : p);
  const verdict = stageVerdict({ ...good, pongs: 5400, clientPings: frozenMinority }, thresholds);
  assert.equal(verdict.pass, false); assert.ok(verdict.reasons.includes('ping_replies_missing')); assert.ok(verdict.reasons.includes('ping_pending_over_2s'));
  const oneClient = { ...good, ready: 1, target: 1, clientPings: [{ client: 0, sent: 100, pongs: 94, pending: 6, oldestPendingMs: 1200, maxPendingAgeMs: 1200 }] };
  assert.equal(stageVerdict(oneClient, thresholds).pass, true, '94 completed plus one in flight reaches exactly 95 percent');
  assert.equal(stageVerdict({ ...oneClient, clientPings: [{ ...oneClient.clientPings[0], pongs: 93 }] }, thresholds).pass, false);
  assert.equal(stageVerdict({ ...oneClient, clientPings: [{ ...oneClient.clientPings[0], pending: 0 }] }, thresholds).pass, false, 'allowance is not fabricated without a pending request');
  for (const change of [{ oldestPendingMs: 2000.1 }, { maxPendingAgeMs: 2000.1 }, { sent: 0, pongs: 0, pending: 0 }]) {
    assert.equal(stageVerdict({ ...oneClient, clientPings: [{ ...oneClient.clientPings[0], ...change }] }, thresholds).pass, false);
  }
});

test('combat coverage requires original-map residence and little downed time, without per-bot hit quotas', () => {
  const good = { ...goodStage(), ownEnemyHits: 1 }, thresholds = { maxRtt: 200, maxGap: 150, combat: true };
  assert.equal(stageVerdict({ ...good, workload: { initialMapResidenceFraction: .95, downedClientFraction: .10 } }, thresholds).pass, true);
  for (const workload of [{ initialMapResidenceFraction: .01, downedClientFraction: .95 }, { initialMapResidenceFraction: .949999, downedClientFraction: 0 }, { initialMapResidenceFraction: 1, downedClientFraction: .100001 }, {}]) {
    assert.equal(stageVerdict({ ...good, workload }, thresholds).pass, false);
  }
});

test('requested cgroup monitoring fails on missing, incomplete or gapped samples and lifetime OOMs', () => {
  const good = { ...goodStage(), durationSeconds: 60, resourceMonitoringRequested: true,
    resources: { samples: 61, sampledSeconds: 60, maxSampleGapMs: 1000, memoryEventsDelta: { oom: 0, oom_kill: 0 }, memoryEventsLifetime: { oom: 0, oom_kill: 0 } } };
  const thresholds = { maxRtt: 200, maxGap: 150 };
  assert.equal(stageVerdict(good, thresholds).pass, true);
  for (const change of [{ resources: null }, { resourceErrors: 1 }, { resourceError: 'ENOENT' },
    { resources: { ...good.resources, samples: 60 } }, { resources: { ...good.resources, sampledSeconds: 59 } },
    { resources: { ...good.resources, maxSampleGapMs: 2100 } }, { resources: { ...good.resources, maxSampleGapMs: undefined } },
    { resources: { ...good.resources, memoryEventsLifetime: { oom: 1, oom_kill: 0 } } }, { cgroupLifetimeMemoryEvents: { oom_kill: 1 } }]) {
    assert.equal(stageVerdict({ ...good, ...change }, thresholds).pass, false);
  }
  assert.equal(stageVerdict({ ...goodStage(), resourceError: 'ENOENT' }, { ...thresholds, cgroup: '/requested' }).pass, false);
});

test('cached token fixtures must be lab accounts for exact origin', () => {
  const origin = 'http://127.0.0.1:3181';
  const cache = { version: 1, labOrigin: origin, accounts: [{ token: 'tok_example', username: 'lab_fixture_1', name: 'LabOne' }] };
  assert.equal(validateAccountCache(cache, origin).length, 1);
  assert.throws(() => validateAccountCache(cache, 'http://127.0.0.1:3182'));
  assert.throws(() => validateAccountCache({ ...cache, accounts: [{ ...cache.accounts[0], username: 'real_user' }] }, origin));
});

test('cgroup resources distinguish CPU quota, throttle periods and OOM events', () => {
  const sample = { memoryBytes: 104857600, memoryPeakBytes: 115343360, memoryLimitBytes: 1879048192, cpuMax: '200000 100000', memoryEvents: { oom_kill: 0 }, cpu: { usage_usec: 0, nr_periods: 0, nr_throttled: 0, throttled_usec: 0 } };
  const result = summarizeResources([{ ...sample, at: 1000 }, { ...sample, at: 11000, cpu: { usage_usec: 10000000, nr_periods: 100, nr_throttled: 20, throttled_usec: 500000 } }]);
  assert.equal(result.meanCpuCores, 1); assert.equal(result.cpuPercentOfQuota, 50);
  assert.equal(result.percentPeriodsThrottled, 20); assert.equal(result.peakSampledMemoryMiB, 100);
  assert.deepEqual(result.memoryEventsDelta, { oom_kill: 0 });
  assert.deepEqual(result.memoryEventsLifetime, { oom_kill: 0 });
  const lifetime = summarizeResources([{ ...sample, at: 1000, memoryEvents: { oom: 1, oom_kill: 1 } }, { ...sample, at: 11000, memoryEvents: { oom: 1, oom_kill: 1 } }]);
  assert.deepEqual(lifetime.memoryEventsDelta, { oom: 0, oom_kill: 0 });
  assert.deepEqual(lifetime.memoryEventsLifetime, { oom: 1, oom_kill: 1 });
});

test('cgroup sampler rejects read errors and malformed mandatory values', async t => {
  const path = await cgroupFixture(t);
  assert.equal((await sampleCgroup(path)).memoryEvents.oom, 0);
  await writeFile(join(path, 'memory.current'), 'not-a-number');
  await assert.rejects(sampleCgroup(path), /Invalid or incomplete/);
  await writeFile(join(path, 'memory.current'), '104857600');
  await writeFile(join(path, 'memory.events'), 'high 0');
  await assert.rejects(sampleCgroup(path), /Invalid or incomplete/);
  await assert.rejects(sampleCgroup(join(path, 'missing')), /ENOENT/);
});

test('Player attributes pongs only to their sending stage and latches overdue requests before cleanup', () => {
  let metrics = freshMetrics(); const old = metrics;
  const player = new Player({}, 0, { pingHz: 1, combat: false }, () => metrics);
  player.ws = { readyState: 1, send() {} }; player.ready = true; player.nextMove = Infinity; player.nextPing = -Infinity;
  player.step(performance.now() - 1000);
  metrics = freshMetrics(); player.step(performance.now());
  player.onMessage(JSON.stringify({ op: 'pong', t: '0:1' }));
  assert.equal(metrics.pongs, 0); assert.equal(player.pingSummary(metrics, performance.now()).pongs, 0);
  player.onMessage(JSON.stringify({ op: 'pong', t: '0:2' }));
  assert.equal(metrics.pongs, 1); assert.equal(player.pingSummary(metrics, performance.now()).sent, 1); assert.equal(old.pongs, 0);
  player.pendingPings.set('old', { at: performance.now() - 61000, metrics });
  player.step(performance.now() + 1000);
  assert.equal(player.pendingPings.has('old'), false);
  assert.ok(player.pingSummary(metrics, performance.now()).maxPendingAgeMs > 60000, 'cleanup cannot erase an overdue failure');
});

test('Player applies native full/delta movement, death, addition, removal and null deletion', () => {
  const metrics = freshMetrics(), player = new Player({}, 0, {}, () => metrics);
  player.selfId = 'self'; const emit = packet => player.onMessage(JSON.stringify(packet));
  emit({ op: 'map', mapId: 'forest', khu: 1, ep: 7, x: 100, y: 100 });
  emit({ op: 'snap2', full: true, sq: 20, ep: 7, t: 1000, pf: [{ id: 'self', x: 100, y: 100, hp: 100, ps: 'old-pose' }, { id: 'old-player', x: 20 }], ef: [{ id: 'bug', t: 'sau_truc', x: 120, y: 100, hp: 5, d: false }, { id: 'old-enemy', x: 40 }] });
  emit({ op: 'snap2', sq: 21, ep: 7, t: 1100, p: [{ id: 'self', x: 110, hp: 80, ps: null }], e: [{ id: 'bug', x: 130, hp: 0, d: true }], pf: [{ id: 'new-player', x: 150 }], ef: [{ id: 'new-enemy', t: 'son_chuot', x: 160, y: 100, hp: 11 }], gp: ['old-player'], ge: ['old-enemy'] });
  assert.deepEqual([player.x, player.y, player.hp], [110, 100, 80]);
  assert.equal(player.snapshotPlayers.get('self').ps, undefined);
  assert.equal(player.snapshotPlayers.has('old-player'), false); assert.equal(player.snapshotPlayers.has('new-player'), true);
  assert.equal(player.snapshotEnemies.has('old-enemy'), false); assert.equal(player.snapshotEnemies.get('bug').d, true);
  assert.equal(player.enemies.find(e => e.id === 'new-enemy').t, 'son_chuot');
  assert.deepEqual([metrics.fullSnapshots, metrics.deltaSnapshots, metrics.hpDecreases, metrics.resyncRequests], [1, 1, 1, 0]);
  emit({ op: 'snap2', sq: 22, ep: 7, t: 1200, p: [{ id: 'self', hp: 0 }] });
  assert.equal(player.downed, true); assert.equal(player.enemies.length, 2, 'unchanged enemies survive a player-only delta');
});

test('Player requests one native resync per broken baseline and resets per map epoch', () => {
  const metrics = freshMetrics(), player = new Player({}, 0, {}, () => metrics), sent = [];
  player.ws = { readyState: 1, send: raw => sent.push(JSON.parse(raw)) }; player.selfId = 'self';
  const emit = packet => player.onMessage(JSON.stringify(packet));
  emit({ op: 'map', mapId: 'forest', khu: 1, ep: 1, x: 10, y: 10 });
  emit({ op: 'snap2', sq: 1, ep: 1, t: 100, p: [{ id: 'self', x: 20 }] });
  emit({ op: 'snap2', sq: 2, ep: 1, t: 200, p: [{ id: 'self', x: 30 }] });
  assert.deepEqual(sent, [{ op: 'resync' }]); assert.equal(player.x, 10);
  emit({ op: 'snap2', full: true, sq: 5, ep: 1, t: 500, pf: [{ id: 'self', x: 50, y: 10, hp: 100 }], ef: [] });
  assert.equal(metrics.resyncRecovered, 1); assert.equal(player.x, 50);
  emit({ op: 'snap2', sq: 7, ep: 1, t: 700, p: [{ id: 'self', x: 70 }] });
  emit({ op: 'snap2', sq: 8, ep: 1, t: 800, p: [{ id: 'self', x: 80 }] });
  assert.equal(sent.length, 2); assert.equal(player.x, 50, 'gapped deltas cannot mutate the accepted world');
  emit({ op: 'snap2', full: true, sq: 9, ep: 1, t: 900, pf: [{ id: 'self', x: 90, y: 10, hp: 100 }], ef: [] });
  emit({ op: 'snap2', sq: 10, ep: 1, t: 1000, p: [{ id: 'self', x: 101 }], e: [{ id: 'unknown-enemy', hp: 0 }] });
  assert.equal(sent.length, 3); assert.equal(player.x, 90, 'unknown enemy preflight must also prevent player changes');
  emit({ op: 'map', mapId: 'village', khu: 1, ep: 2, x: 200, y: 200 });
  assert.equal(player.snapshotPlayers.size, 0); assert.equal(player.resyncPending, false);
  emit({ op: 'snap2', full: true, sq: 99, ep: 1, t: 1100, pf: [{ id: 'self', x: 999 }], ef: [] });
  assert.equal(player.x, 200); assert.equal(metrics.staleSnapshots, 1); assert.equal(sent.length, 3);
  emit({ op: 'snap2', full: true, sq: 1, ep: 2, t: 1200, pf: [{ id: 'self', x: 210, y: 200, hp: 100 }], ef: [] });
  emit({ op: 'snap2', sq: 2, ep: 2, t: 1300, p: [{ id: 'self', x: 220 }] });
  assert.equal(player.x, 220); assert.equal(metrics.resyncRequests, 3); assert.equal(metrics.snapshotApplyErrors, 3);
});

test('native equal-sequence full resync restores baseline without manufacturing tick progress', () => {
  const metrics = freshMetrics(), player = new Player({}, 0, {}, () => metrics);
  player.selfId = 'self'; const emit = packet => player.onMessage(JSON.stringify(packet));
  emit({ op: 'map', mapId: 'forest', khu: 1, ep: 1, x: 0, y: 0 });
  const full = { op: 'snap2', full: true, sq: 5, ep: 1, t: 1000, pf: [{ id: 'self', x: 10, y: 10, hp: 100 }], ef: [] };
  emit(full); const lastProgress = player.lastSnap;
  emit({ op: 'snap2', sq: 7, ep: 1, t: 1200, p: [{ id: 'self', x: 70 }] });
  for (let i = 0; i < 20; i++) emit({ ...full, t: 1300 + i });
  assert.equal(metrics.resyncRecovered, 1); assert.equal(player.resyncPending, false);
  assert.equal(player.snapshots, 1); assert.equal(metrics.snapshots, 1); assert.equal(metrics.repeatedFullSnapshots, 20);
  assert.equal(player.lastSnap, lastProgress); assert.equal(player.lastServerT, 1000); assert.equal(metrics.snapshotGap.count, 0);
  emit({ ...full, sq: 4 });
  assert.equal(player.snapshotSq, 5); assert.equal(player.x, 10); assert.equal(metrics.snapshotApplyErrors, 2);
  emit({ op: 'map', mapId: 'village', khu: 1, ep: 2, x: 100, y: 100 });
  emit({ ...full, ep: 2, sq: 1 });
  assert.equal(player.snapshotSq, 1); assert.equal(player.snapshots, 2, 'new map epoch allows a lower initial sequence');
});

test('empty ordinary full snapshots and malformed sequence/time cannot pass, with native tam_ma ghost exception', () => {
  for (const change of [{ pf: [] }, { pf: undefined }, { ef: undefined }, { sq: -1 }, { sq: 1.5 }, { sq: '1' }, { t: null }]) {
    const metrics = freshMetrics(), player = new Player({}, 0, {}, () => metrics);
    player.selfId = 'self'; player.mapId = 'forest';
    player.onMessage(JSON.stringify({ op: 'snap2', full: true, sq: 1, ep: 1, t: 1000, pf: [{ id: 'self', x: 1, y: 1, hp: 100 }], ef: [], ...change }));
    assert.equal(metrics.snapshotApplyErrors, 1); assert.equal(player.snapshots, 0); assert.equal(player.snapshotSq, -1);
  }
  const metrics = freshMetrics(), player = new Player({}, 0, {}, () => metrics);
  player.selfId = 'hidden-ghost'; player.mapId = 'tam_ma';
  player.onMessage(JSON.stringify({ op: 'snap2', full: true, sq: 1, ep: 1, t: 1000, pf: [], ef: [] }));
  assert.equal(metrics.snapshotApplyErrors, 0); assert.equal(player.snapshots, 1);
});

test('real harness measures native protocol activity, rejects missing monitoring and final cleanup OOM, and closes every client', async t => {
  const previousFetch = globalThis.fetch, previousWebSocket = globalThis.WebSocket;
  const sockets = []; let onFixtureClose;
  class FixtureSocket extends EventTarget {
    constructor() {
      super(); this.readyState = 0; this.sq = 0; this.x = 100; this.y = 100; sockets.push(this);
      queueMicrotask(() => { this.readyState = 1; this.dispatchEvent(new Event('open')); });
    }
    emit(packet) { this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(packet) })); }
    send(raw) {
      const p = JSON.parse(raw);
      if (p.op === 'hello') queueMicrotask(() => {
        this.emit({ op: 'welcome', selfId: 'fixture-player', hasChar: true });
        this.emit({ op: 'map', mapId: 'rung_truc', khu: 1, ep: 1, x: 100, y: 100 });
        this.timer = setInterval(() => this.emit({ op: 'snap2', full: true, ep: 1, sq: ++this.sq, t: Date.now(), pf: [{ id: 'fixture-player', x: this.x, y: this.y, hp: 100 }], ef: [{ id: 'fixture-enemy', x: 120, y: 100, hp: 100 }] }), 100);
      });
      if (p.op === 'ping') this.emit({ op: 'pong', t: p.t });
      if (p.op === 'move') { this.x = p.x; this.y = p.y; }
      if (p.op === 'attack') { assert.equal(p.targetId, 'fixture-enemy'); this.emit({ op: 'act', k: 'attack', id: 'fixture-player' }); this.emit({ op: 'hit', id: 'fixture-enemy', by: 'fixture-player', dmg: 5 }); }
    }
    close() { clearInterval(this.timer); this.readyState = 3; onFixtureClose?.(); const event = new Event('close'); event.code = 1000; this.dispatchEvent(event); }
  }
  globalThis.WebSocket = FixtureSocket;
  globalThis.fetch = async url => new Response(JSON.stringify(String(url).endsWith('/ready') ? { ok: true } : { access_token: 'tok_fixture', user: { id: 'fixture-player' } }), { status: 200, headers: { 'Content-Type': 'application/json' } });
  try {
    const options = parseOptions(['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable', '--stages', '1', '--duration', '2', '--warmup', '0']);
    const result = await run(options);
    assert.equal(result.status, 'all_tested_stages_passed'); assert.equal(result.highestPassingPlayers, 1);
    assert.ok(result.stages[0].ownEnemyHits > 0); assert.ok(result.stages[0].movesSent > 0);
    assert.ok(result.stages[0].pingRtt.count > 0); assert.ok(result.stages[0].serverTickGap.count > 0);
    assert.equal(result.stages[0].totalRegisteredAccounts, 1); assert.equal(sockets.every(s => s.readyState === 3), true);
    assert.equal(result.stages[0].clientPings.length, 1); assert.ok(result.stages[0].clientPings[0].sent > 0);
    const path = await cgroupFixture(t);
    const missing = await run({ ...options, duration: .1, cgroup: join(path, 'missing') });
    assert.equal(missing.status, 'threshold_reached'); assert.ok(missing.stages[0].verdict.reasons.includes('resource_sampling_failed'));
    assert.ok(missing.resourceErrors.length > 0); assert.equal(missing.stages[0].resources, null);
    onFixtureClose = () => writeFileSync(join(path, 'memory.events'), 'low 0\nhigh 0\nmax 0\noom 1\noom_kill 1');
    const lateOom = await run({ ...options, cgroup: path });
    assert.equal(lateOom.stages[0].resources.memoryEventsLifetime.oom_kill, 0, 'measured window itself had no OOM');
    assert.equal(lateOom.resourcesSummary.memoryEventsLifetime.oom_kill, 1);
    assert.equal(lateOom.status, 'threshold_reached'); assert.equal(lateOom.highestPassingPlayers, 0);
    assert.ok(lateOom.stages[0].verdict.reasons.includes('server_memory_exhausted'));
    onFixtureClose = undefined;
  } finally { for (const socket of sockets) socket.close(); globalThis.fetch = previousFetch; globalThis.WebSocket = previousWebSocket; }
});

test('interrupted account preparation is reported as interrupted with a completed-stage summary', async () => {
  const previousFetch = globalThis.fetch, previousWebSocket = globalThis.WebSocket;
  globalThis.WebSocket = class {};
  globalThis.fetch = async url => {
    if (String(url).endsWith('/ready')) return new Response('{}', { status: 200 });
    process.emit('SIGINT');
    return new Response(JSON.stringify({ access_token: 'tok_fixture', user: { id: 'fixture' } }), { status: 200 });
  };
  try {
    const options = parseOptions(['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable', '--stages', '1', '--duration', '2', '--warmup', '0', '--signup-rate', '20']);
    const result = await run(options);
    assert.equal(result.status, 'interrupted');
    assert.equal(result.interrupted, true);
    assert.equal(result.highestPassingPlayers, 0);
    assert.equal(result.firstFailingPlayers, null);
    assert.deepEqual(result.stages, []);
    assert.match(result.error, /Interrupted/);
  } finally { globalThis.fetch = previousFetch; globalThis.WebSocket = previousWebSocket; }
});
