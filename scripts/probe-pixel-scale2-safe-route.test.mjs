import test from 'node:test';
import http from 'node:http';
import assert from 'node:assert/strict';
import { mkdtemp, writeFile, readFile, stat, rm } from 'node:fs/promises';
import { writeFileSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { buildRouteGeometry, chooseSafePveIntent, advanceSafeMove, findSafeWaypoint, segmentClear, routeCircles, nativeStagePrecondition, fetchLabRequest, Histogram, choosePveIntent, eligibleEnemy, parseOptions, sampleCgroup, stageVerdict, summarizeResources, validateAccountCache, validateLabUrl, assertStoredPopulation, validatePixelLabInspection } from './probe-pixel-scale2-safe-route-lib.mjs';
import { Player, freshMetrics, run } from './probe-pixel-scale2-safe-route.mjs';

const fixtureGeometry = buildRouteGeometry({ MapData:{ forest:{id:'thanh_truc_lam',width:40,height:30,portals:[],enemies:[]}, village:{id:'tan_vien',portals:[{tx:7,ty:29,toMap:'thanh_truc_lam'}]} }, ENEMY_DEFS:{} });
const realSql = readFileSync(new URL('../database.sql', import.meta.url), 'utf8');
const realWorld = JSON.parse(realSql.split('$pixel_seed_world_data$')[1]);
const realGeometry = buildRouteGeometry(realWorld);

test('safe-route geometry comes from the actual SQL map and native guard definitions', () => {
  assert.equal(realGeometry.mapId, 'thanh_truc_lam');
  assert.deepEqual([realGeometry.width, realGeometry.height], [1280, 960]);
  assert.equal(realGeometry.circles.filter(c => c.kind === 'portal').length, 6);
  assert.ok(realGeometry.circles.filter(c => c.kind === 'guard' && c.type === 'tieu_su').every(c => c.r >= 230));
  assert.ok(realGeometry.nodes.length > 500);
  assert.match(realGeometry.sourceHash, /^[a-f0-9]{64}$/);
  assert.throws(() => buildRouteGeometry({}), /catalog/);
});

test('real-catalog route preserves native movement budget and combat reach from spawn', () => {
  const allowed = ['sau_truc', 'son_chuot'];
  const enemies = realGeometry.map.enemies.map(e => ({ id:e.id, t:e.type, x:e.tx*32+16, y:e.ty*32+16, hp:realGeometry.enemyDefs[e.type]?.hp ?? 1 }));
  for (let client = 0; client < 20; client++) {
    let current = {x:240,y:80}, reached = false;
    for (let tick = 0; tick < 150; tick++) {
      const intent = chooseSafePveIntent(enemies,current.x,current.y,allowed,realGeometry,client,tick*100);
      const next = advanceSafeMove(current,intent.waypoint,10,intent.approachingEnemy?24:0,realGeometry,enemies,allowed);
      assert.ok(Math.hypot(next.x-current.x,next.y-current.y) <= 10.001);
      assert.ok(segmentClear(current,next,routeCircles(realGeometry,enemies,allowed),true));
      assert.ok(realGeometry.circles.filter(c=>c.kind==='guard').every(c=>Math.hypot(next.x-c.x,next.y-c.y)>=c.r-.001));
      assert.notEqual(Math.floor(next.y/32),0,'never occupies a browser automatic portal tile');
      current=next;
      if(intent.enemy && Math.hypot(intent.enemy.x-current.x,intent.enemy.y-current.y)<=40) {reached=true;break;}
    }
    assert.ok(reached,`client ${client} must reach genuine native ordinary-PvE basic attack range`);
  }
});

test('real-catalog path detours instead of crossing the guard wander and aggro envelope', () => {
  const a={x:240,y:208}, b={x:800,y:208};
  assert.equal(segmentClear(a,b,realGeometry.circles),false);
  let current=a;
  for(let tick=0;tick<500 && Math.hypot(current.x-b.x,current.y-b.y)>3;tick++) {
    const target=findSafeWaypoint(current,b,realGeometry);
    assert.ok(target,'safe native-coordinate detour exists');
    const next=advanceSafeMove(current,target,10,0,realGeometry,[],['sau_truc','son_chuot']);
    assert.ok(segmentClear(current,next,realGeometry.circles,true));current=next;
  }
  assert.ok(Math.hypot(current.x-b.x,current.y-b.y)<=3);
});

test('final movement validation rejects unsafe post-plan displacement and off-map vectors', () => {
  const current={x:240,y:208};
  const unsafe=advanceSafeMove(current,{x:432,y:336},500,0,realGeometry,[],['sau_truc','son_chuot']);
  assert.equal(unsafe.blocked,true);assert.deepEqual([unsafe.x,unsafe.y],[current.x,current.y]);
  assert.equal(advanceSafeMove(current,{x:-1,y:-1},500,0,realGeometry,[],[]).blocked,true);
  const live={id:'wandering-guard',t:'tieu_su',x:240,y:280,hp:20000};
  const circles=routeCircles(realGeometry,[live],['sau_truc','son_chuot']);
  assert.ok(circles.some(c=>c.kind==='liveGuard'));
  assert.equal(segmentClear({x:240,y:80},{x:240,y:240},circles),false);
});

test('premeasurement native map channel alive and snapshot baseline are fail-closed', () => {
  const options={scenario:'distributed',rooms:5,expectedMap:'thanh_truc_lam'};
  const good={index:0,ready:true,mapId:'thanh_truc_lam',khu:1,downed:false,snapshotSq:1};
  assert.deepEqual(nativeStagePrecondition([good],options),[]);
  for(const change of [{mapId:'tan_vien'},{khu:2},{downed:true},{ready:false},{snapshotSq:-1},{snapshotSq:undefined}]) assert.equal(nativeStagePrecondition([{...good,...change}],options).length,1);
});

test('persisted village recovery uses bounded native walk and explicit proximity-checked enter', async () => {
  const metrics=freshMetrics(), packets=[];
  const player=new Player({},0,{routeGeometry:realGeometry,expectedMap:'thanh_truc_lam',timeout:3},()=>metrics);
  Object.assign(player,{mapId:'tan_vien',khu:1,ep:1,x:272,y:800,snapshotSq:1});
  player.ws={readyState:1,send(raw){
    const p=JSON.parse(raw);packets.push(p);
    if(p.op==='move') {assert.ok(Math.hypot(p.x-player.x,p.y-player.y)<=10.001);queueMicrotask(()=>player.onMessage(JSON.stringify({op:'you',x:p.x,y:p.y})));}
    if(p.op==='enter') {assert.ok(Math.hypot(player.x-272,player.y-944)<=96.001);queueMicrotask(()=>player.onMessage(JSON.stringify({op:'map',mapId:'thanh_truc_lam',khu:1,soKhu:5,ep:2,x:272,y:48})));}
  }};
  const map=await player.returnToNativeForest();
  assert.equal(map.mapId,'thanh_truc_lam');assert.equal(player.ready,false);
  assert.ok(packets.some(p=>p.op==='move'));assert.equal(packets.filter(p=>p.op==='enter').length,1);
  assert.equal(packets.some(p=>p.op==='revive'),false);
});
const fixtureLabId = 'f'.repeat(64);
const population = n => ({ accounts: n, accountCharacters: n, characters: n, labAccounts: n, orphanCharacters: 0 });
async function runFixture(options) {
  let firstPopulationRead = true;
  return run(options, {
    readRouteCatalog: async () => fixtureGeometry, inspectLab: async () => ({ id: fixtureLabId, ...(options.cgroup ? { cgroup: options.cgroup } : {}) }),
    readPopulation: async () => { const count = firstPopulationRead ? 0 : options.storedAccounts; firstPopulationRead = false; return population(count); },
  });
}
const goodStage = () => ({ ready: 100, target: 100, dropped: 0, serverErrors: 0, parseErrors: 0, stalledClients: 0,
  requestedDurationSeconds: 60, durationSeconds: 60, measurementInterrupted: false,
  pingRtt: { count: 100, p95: 50 }, snapshotGap: { count: 100, p95: 110 }, minClientSnapshotHz: 9.9,
  eventLoopLag: { p95: 5 }, driverCpuCores: .3, pingsSent: 6000, pongs: 6000,
  maxSnapshotAgeMs: 100, clientSnapshots: Array.from({ length: 100 }, (_, client) => ({ client, currentAgeMs: 50, maxAgeMs: 100 })),
  clientActions: Array.from({ length: 100 }, (_, client) => ({ client, movesSent: 60, authoritativePositionChanges: 20 })),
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
  assert.deepEqual(parseOptions([...base, '--stored-accounts', '800', '--stages', '50,200,800']).stages, [50, 200, 800]);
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
  const oneClient = { ...good, ready: 1, target: 1, clientSnapshots: good.clientSnapshots.slice(0, 1), clientActions: good.clientActions.slice(0, 1), clientPings: [{ client: 0, sent: 100, pongs: 94, pending: 6, oldestPendingMs: 1200, maxPendingAgeMs: 1200 }] };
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
  const cache = { version: 2, labOrigin: origin, labId: 'f'.repeat(64), accounts: [{ token: 'tok_example', username: 'lab_fixture_1', name: 'LabOne' }] };
  assert.equal(validateAccountCache(cache, origin, 'f'.repeat(64)).length, 1);
  assert.throws(() => validateAccountCache(cache, 'http://127.0.0.1:3182', 'f'.repeat(64)));
  assert.throws(() => validateAccountCache({ ...cache, accounts: [{ ...cache.accounts[0], username: 'real_user' }] }, origin, 'f'.repeat(64)));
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
  const player = new Player({}, 0, { routeGeometry: fixtureGeometry, pingHz: 1, combat: false }, () => metrics);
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
  const metrics = freshMetrics(), player = new Player({}, 0, { routeGeometry: fixtureGeometry,}, () => metrics);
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
  const metrics = freshMetrics(), player = new Player({}, 0, { routeGeometry: fixtureGeometry,}, () => metrics), sent = [];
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
  const metrics = freshMetrics(), player = new Player({}, 0, { routeGeometry: fixtureGeometry,}, () => metrics);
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
    const metrics = freshMetrics(), player = new Player({}, 0, { routeGeometry: fixtureGeometry,}, () => metrics);
    player.selfId = 'self'; player.mapId = 'forest';
    player.onMessage(JSON.stringify({ op: 'snap2', full: true, sq: 1, ep: 1, t: 1000, pf: [{ id: 'self', x: 1, y: 1, hp: 100 }], ef: [], ...change }));
    assert.equal(metrics.snapshotApplyErrors, 1); assert.equal(player.snapshots, 0); assert.equal(player.snapshotSq, -1);
  }
  const metrics = freshMetrics(), player = new Player({}, 0, { routeGeometry: fixtureGeometry,}, () => metrics);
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
      if (['ping', 'move', 'attack'].includes(p.op)) this.startedPlaying = true;
      if (p.op === 'hello') queueMicrotask(() => {
        this.emit({ op: 'welcome', selfId: 'fixture-player', hasChar: true });
        this.emit({ op: 'map', mapId: 'thanh_truc_lam', soKhu: 5, khu: 1, ep: 1, x: 100, y: 100 });
        this.timer = setInterval(() => this.emit({ op: 'snap2', full: true, ep: 1, sq: ++this.sq, t: Date.now(), pf: [{ id: 'fixture-player', x: this.x, y: this.y, hp: 100 }], ef: [{ id: 'fixture-enemy', x: 170, y: 100, hp: 100 }] }), 100);
      });
      if (p.op === 'ping') this.emit({ op: 'pong', t: p.t });
      if (p.op === 'move') { this.x = p.x; this.y = p.y; }
      if (p.op === 'attack') { assert.equal(p.targetId, 'fixture-enemy'); this.emit({ op: 'act', k: 'attack', id: 'fixture-player' }); this.emit({ op: 'hit', id: 'fixture-enemy', by: 'fixture-player', dmg: 5 }); }
    }
    close() { clearInterval(this.timer); this.readyState = 3; if (this.startedPlaying) onFixtureClose?.(); const event = new Event('close'); event.code = 1000; this.dispatchEvent(event); }
  }
  globalThis.WebSocket = FixtureSocket;
  globalThis.fetch = async url => new Response(JSON.stringify(String(url).endsWith('/ready') ? { ok: true } : { access_token: 'tok_fixture', user: { id: 'fixture-player' } }), { status: 200, headers: { 'Content-Type': 'application/json' } });
  try {
    const options = parseOptions(['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable', '--stored-accounts', '1', '--stages', '1', '--duration', '2', '--warmup', '0']);
    const result = await runFixture(options);
    assert.equal(result.status, 'all_tested_stages_passed'); assert.equal(result.highestPassingPlayers, 1);
    assert.ok(result.stages[0].ownEnemyHits > 0); assert.ok(result.stages[0].movesSent > 0);
    assert.ok(result.stages[0].pingRtt.count > 0); assert.ok(result.stages[0].serverTickGap.count > 0);
    assert.equal(result.stages[0].totalRegisteredAccounts, 1); assert.equal(sockets.every(s => s.readyState === 3), true);
    assert.equal(result.stages[0].clientPings.length, 1); assert.ok(result.stages[0].clientPings[0].sent > 0);
    const stage = result.stages[0];
    assert.equal(Date.parse(stage.measurementStartedAt), stage.measurementStartedEpochMs);
    assert.equal(Date.parse(stage.measurementEndedAt), stage.measurementEndedEpochMs);
    assert.ok(stage.measurementEndedEpochMs - stage.measurementStartedEpochMs >= 1990);
    assert.ok(stage.roomProgress['thanh_truc_lam:1'].authoritativePositionChanges > 0);
    assert.deepEqual(stage.storedPopulation, population(1)); assert.deepEqual(stage.populationAfterStage, population(1));
    const path = await cgroupFixture(t);
    const missing = await runFixture({ ...options, duration: .1, cgroup: join(path, 'missing') });
    assert.equal(missing.status, 'threshold_reached'); assert.ok(missing.stages[0].verdict.reasons.includes('resource_sampling_failed'));
    assert.ok(missing.resourceErrors.length > 0); assert.equal(missing.stages[0].resources, null);
    onFixtureClose = () => writeFileSync(join(path, 'memory.events'), 'low 0\nhigh 0\nmax 0\noom 1\noom_kill 1');
    const lateOom = await runFixture({ ...options, cgroup: path });
    assert.equal(lateOom.stages[0].resources.memoryEventsLifetime.oom_kill, 0, 'measured window itself had no OOM');
    assert.equal(lateOom.resourcesSummary.memoryEventsLifetime.oom_kill, 1);
    assert.equal(lateOom.status, 'threshold_reached'); assert.equal(lateOom.highestPassingPlayers, 0);
    assert.ok(lateOom.stages[0].verdict.reasons.includes('server_memory_exhausted'));
    onFixtureClose = undefined;
    let populationReads = 0;
    const changedPopulation = await run({ ...options, duration: .2 }, {
      readRouteCatalog: async () => fixtureGeometry, inspectLab: async () => ({ id: fixtureLabId }),
      readPopulation: async () => {
        populationReads++;
        return populationReads === 1 ? population(0) : populationReads === 4 ? { ...population(1), characters: 0 } : population(1);
      },
    });
    assert.equal(changedPopulation.stages.length, 1, 'a post-measurement SQL failure must retain the completed stage');
    assert.equal(changedPopulation.stages[0].verdict.pass, false);
    assert.ok(changedPopulation.stages[0].verdict.reasons.includes('stored_population_changed'));
    assert.match(changedPopulation.stages[0].populationError, /exactly 1/);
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
    const options = parseOptions(['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable', '--stored-accounts', '1', '--stages', '1', '--duration', '2', '--warmup', '0', '--signup-rate', '20']);
    const result = await runFixture(options);
    assert.equal(result.status, 'interrupted');
    assert.equal(result.interrupted, true);
    assert.equal(result.highestPassingPlayers, 0);
    assert.equal(result.firstFailingPlayers, null);
    assert.deepEqual(result.stages, []);
    assert.match(result.error, /Interrupted/);
  } finally { globalThis.fetch = previousFetch; globalThis.WebSocket = previousWebSocket; }
});

test('verdict fails nonfinite, missing, or incomplete durations and explicit interruption even after the full window', () => {
  const thresholds = { maxRtt: 200, maxGap: 150 }, good = goodStage();
  assert.equal(stageVerdict(good, thresholds).pass, true);
  for (const change of [{ durationSeconds: NaN }, { durationSeconds: Infinity }, { durationSeconds: undefined }, { durationSeconds: 0 },
    { requestedDurationSeconds: NaN }, { requestedDurationSeconds: Infinity }, { requestedDurationSeconds: undefined }, { requestedDurationSeconds: 0 }]) {
    assert.ok(stageVerdict({ ...good, ...change }, thresholds).reasons.includes('measurement_duration_invalid'));
  }
  const confirmation = { ...good, requestedDurationSeconds: 120, durationSeconds: 119.998 };
  assert.ok(stageVerdict(confirmation, thresholds).reasons.includes('measurement_duration_incomplete'));
  assert.equal(stageVerdict({ ...confirmation, durationSeconds: 119.999 }, thresholds).pass, true, 'only one millisecond of rounding tolerance is permitted');
  assert.equal(stageVerdict({ ...confirmation, durationSeconds: 120 }, thresholds).pass, true);
  assert.ok(stageVerdict({ ...good, measurementInterrupted: true }, thresholds).reasons.includes('measurement_interrupted'), 'explicit measurement interruption never passes even with a complete duration');
});

test('SIGINT and SIGTERM during native gameplay retain partial confirmation metrics but never passing capacity', async () => {
  const previousFetch = globalThis.fetch, previousWebSocket = globalThis.WebSocket;
  const sockets = []; let signal, signalAt = null;
  class InterruptedGameplaySocket extends EventTarget {
    constructor() { super(); this.readyState = 0; this.sq = 0; this.x = 100; this.y = 100; sockets.push(this); queueMicrotask(() => { this.readyState = 1; this.dispatchEvent(new Event('open')); }); }
    emit(packet) { this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(packet) })); }
    send(raw) {
      const packet = JSON.parse(raw);
      if (packet.op === 'hello') queueMicrotask(() => {
        this.emit({ op: 'welcome', selfId: 'native-self', hasChar: true });
        this.emit({ op: 'map', mapId: 'thanh_truc_lam', soKhu: 5, khu: 1, ep: 1, x: 100, y: 100 });
        this.timer = setInterval(() => this.emit({ op: 'snap2', full: true, sq: ++this.sq, ep: 1, t: Date.now(), pf: [{ id: 'native-self', x: this.x, y: this.y, hp: 100 }], ef: [{ id: 'native-enemy', x: 170, y: 100, hp: 100 }] }), 100);
      });
      if (packet.op === 'ping') this.emit({ op: 'pong', t: packet.t });
      if (packet.op === 'move') {
        this.x = packet.x; this.y = packet.y;
        // Five native ticks follow the paced connection ramp, so the signal is
        // delivered inside measurement rather than signup/auth/preparation.
        if (this.sq >= 5 && signalAt === null) { signalAt = Date.now(); process.emit(signal); }
      }
      if (packet.op === 'attack') this.emit({ op: 'hit', id: 'native-enemy', by: 'native-self', dmg: 5 });
    }
    close() { clearInterval(this.timer); this.readyState = 3; const event = new Event('close'); event.code = 1000; this.dispatchEvent(event); }
  }
  globalThis.WebSocket = InterruptedGameplaySocket;
  globalThis.fetch = async url => new Response(JSON.stringify(String(url).endsWith('/ready') ? { ok: true } : { access_token: 'tok_interrupted', user: { id: 'native-self' } }), { status: 200 });
  try {
    const options = parseOptions(['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable', '--stored-accounts', '1', '--stages', '1', '--duration', '120', '--warmup', '0']);
    for (signal of ['SIGINT', 'SIGTERM']) {
      signalAt = null;
      const report = await runFixture(options), stage = report.stages[0];
      assert.equal(report.status, 'interrupted'); assert.equal(report.interrupted, true); assert.equal(report.stages.length, 1);
      assert.equal(report.highestPassingPlayers, 0); assert.equal(report.firstFailingPlayers, 1);
      assert.equal(stage.requestedDurationSeconds, 120); assert.equal(stage.measurementInterrupted, true);
      assert.ok(stage.durationSeconds > 0 && stage.durationSeconds < 119.999); assert.equal(stage.verdict.pass, false);
      assert.ok(stage.verdict.reasons.includes('measurement_interrupted')); assert.ok(stage.verdict.reasons.includes('measurement_duration_incomplete'));
      assert.ok(signalAt >= stage.measurementStartedEpochMs && signalAt <= stage.measurementEndedEpochMs, 'signal must occur within the recorded measurement window');
      assert.ok(stage.snapshots > 0 && stage.movesSent > 0 && stage.ownEnemyHits > 0 && stage.pingRtt.count > 0, 'partial native gameplay evidence remains in the report');
      assert.ok(sockets.every(socket => socket.readyState === 3));
    }
  } finally { for (const socket of sockets) socket.close(); globalThis.fetch = previousFetch; globalThis.WebSocket = previousWebSocket; }
});

test('verdict retains every unexpected admission/warmup protocol error after recovery', () => {
  const good = goodStage(), thresholds = { maxRtt: 200, maxGap: 150 };
  for (const key of ['parseErrors', 'snapshotApplyErrors', 'snapshotWaitingForResync', 'resyncRequests', 'resyncRecovered']) {
    assert.ok(stageVerdict({ ...good, ramp: { [key]: 1 } }, thresholds).reasons.includes('ramp_protocol_errors'), key);
  }
  for (const key of ['serverErrors', 'dropped']) assert.ok(stageVerdict({ ...good, ramp: { [key]: 1 } }, thresholds).reasons.includes('ramp_transport_errors'), key);
  assert.equal(stageVerdict({ ...good, ramp: { staleSnapshots: 1, repeatedFullSnapshots: 1, seqGaps: 1 } }, thresholds).pass, true, 'native stale epochs and equal/full resync sequence counters remain diagnostic rather than invented protocol errors');
});

test('malformed and gapped native admission/warmup traffic remains a failure after full recovery before measurement', async () => {
  const previousFetch = globalThis.fetch, previousWebSocket = globalThis.WebSocket;
  const sockets = []; let phase, socketIndex = 0, injectedAt = null, recoveredAt = null;
  class RecoveredProtocolSocket extends EventTarget {
    constructor() { super(); this.readyState = 0; this.sq = 0; this.nativeTicks = 0; this.x = 100; this.y = 100; this.preparation = socketIndex++ === 0; sockets.push(this); queueMicrotask(() => { this.readyState = 1; this.dispatchEvent(new Event('open')); }); }
    emit(packet) { this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(packet) })); }
    full() { this.emit({ op: 'snap2', full: true, sq: ++this.sq, ep: 1, t: Date.now(), pf: [{ id: 'native-self', x: this.x, y: this.y, hp: 100 }], ef: [{ id: 'native-enemy', x: 400, y: 100, hp: 100 }] }); }
    send(raw) {
      const packet = JSON.parse(raw);
      if (packet.op === 'hello') queueMicrotask(() => {
        this.emit({ op: 'welcome', selfId: 'native-self', hasChar: true });
        this.emit({ op: 'map', mapId: 'thanh_truc_lam', soKhu: 5, khu: 1, ep: 1, x: 100, y: 100 });
        this.timer = setInterval(() => {
          this.full(); this.nativeTicks++;
          if (!this.preparation && injectedAt === null && this.nativeTicks === (phase === 'admission' ? 1 : 4)) {
            injectedAt = Date.now();
            this.dispatchEvent(new MessageEvent('message', { data: '{ malformed native packet' }));
            this.sq += 2; this.emit({ op: 'snap2', sq: this.sq, ep: 1, t: Date.now(), p: [{ id: 'native-self', x: this.x }] });
            this.emit({ op: 'snap2', sq: ++this.sq, ep: 1, t: Date.now(), p: [{ id: 'native-self', x: this.x }] });
          }
        }, 100);
      });
      if (packet.op === 'resync') this.resyncTimer = setTimeout(() => { this.full(); recoveredAt = Date.now(); }, 5);
      if (packet.op === 'ping') this.emit({ op: 'pong', t: packet.t });
      if (packet.op === 'move') { this.x = packet.x; this.y = packet.y; }
      if (packet.op === 'attack') this.emit({ op: 'hit', id: 'native-enemy', by: 'native-self', dmg: 5 });
    }
    close() { clearInterval(this.timer); clearTimeout(this.resyncTimer); this.readyState = 3; const event = new Event('close'); event.code = 1000; this.dispatchEvent(event); }
  }
  globalThis.WebSocket = RecoveredProtocolSocket;
  globalThis.fetch = async url => new Response(JSON.stringify(String(url).endsWith('/ready') ? { ok: true } : { access_token: 'tok_recovered', user: { id: 'native-self' } }), { status: 200 });
  try {
    const options = parseOptions(['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable', '--stored-accounts', '1', '--stages', '1', '--duration', '2', '--warmup', '0.5']);
    for (phase of ['admission', 'warmup']) {
      socketIndex = 0; injectedAt = null; recoveredAt = null;
      const report = await runFixture(options), stage = report.stages[0];
      assert.equal(report.status, 'threshold_reached'); assert.equal(report.highestPassingPlayers, 0); assert.equal(report.firstFailingPlayers, 1);
      assert.ok(injectedAt !== null && recoveredAt !== null && recoveredAt < stage.measurementStartedEpochMs, `${phase} traffic recovered before measurement`);
      assert.equal(stage.parseErrors, 0); assert.equal(stage.snapshotApplyErrors, 0); assert.equal(stage.snapshotWaitingForResync, 0); assert.equal(stage.resyncRequests, 0);
      assert.equal(stage.ramp.parseErrors, 1); assert.equal(stage.ramp.snapshotApplyErrors, 1); assert.equal(stage.ramp.snapshotWaitingForResync, 1);
      assert.equal(stage.ramp.resyncRequests, 1); assert.equal(stage.ramp.resyncRecovered, 1); assert.equal(stage.ramp.snapshotErrorExamples[0].why, 'sequence_gap');
      assert.equal(stage.verdict.pass, false); assert.ok(stage.verdict.reasons.includes('ramp_protocol_errors'));
      assert.equal(stageVerdict({ ...stage, ramp: {} }, options).pass, true, 'healthy measured counters alone would otherwise falsely pass this recovered protocol failure');
      assert.ok(stage.snapshots > 0 && stage.ownEnemyHits > 0 && stage.movesSent > 0); assert.ok(sockets.every(socket => socket.readyState === 3));
    }
  } finally { for (const socket of sockets) socket.close(); globalThis.fetch = previousFetch; globalThis.WebSocket = previousWebSocket; }
});

test('scale2 population options are fixed, integral, and cannot undershoot a requested stage', () => {
  const base = ['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable'];
  const options = parseOptions([...base, '--scenario', 'distributed', '--rooms', '5', '--stages', '50,100,200', '--stored-accounts', '200', '--prepare-only', 'true']);
  assert.equal(options.storedAccounts, 200); assert.equal(options.prepareOnly, true);
  assert.equal(options.duration, 30); assert.equal(options.warmup, 10); assert.equal(options.connectRate, 5);
  assert.equal(options.expectedMap, 'thanh_truc_lam');
  for (const extra of [['--stored-accounts', '50'], ['--stored-accounts', '200.5'], ['--stored-accounts', '3001'], ['--prepare-only', 'yes'], ['--lab-name', '../../live']]) assert.throws(() => parseOptions([...base, ...extra]));
});

test('SQL verification requires exactly the fixed lab account AND character population', () => {
  assert.deepEqual(assertStoredPopulation(population(200), 200), population(200));
  for (const change of [{ accounts: 201 }, { characters: 199 }, { accountCharacters: 199 }, { labAccounts: 199 }, { orphanCharacters: 1 }]) assert.throws(() => assertStoredPopulation({ ...population(200), ...change }, 200));
});

test('lab verification binds exact loopback origin, immutable binary label, private database and resource envelope', () => {
  const container = { Id: fixtureLabId, State: { Running: true, Pid: 1234 },
    Config: { Env: ['POSTGRES_DB=pixel_lab', 'POSTGRES_USER=pixel_lab'], Labels: { 'vn.tutienpixel.disposable-capacity-lab': 'true', 'vn.tutienpixel.binary-sha256': 'a'.repeat(64) } },
    HostConfig: { NanoCpus: 2e9, Memory: 1792 * 1048576, MemorySwap: 1792 * 1048576, Privileged: false },
    NetworkSettings: { Ports: { '3001/tcp': [{ HostIp: '127.0.0.1', HostPort: '3191' }], '5432/tcp': null } } };
  assert.equal(validatePixelLabInspection(container, 'http://127.0.0.1:3191').id, fixtureLabId);
  const bad = mutate => { const copy = structuredClone(container); mutate(copy); assert.throws(() => validatePixelLabInspection(copy, 'http://127.0.0.1:3191')); };
  bad(c => c.HostConfig.MemorySwap = -1); bad(c => c.HostConfig.NanoCpus = 4e9); bad(c => c.HostConfig.Privileged = true);
  bad(c => c.NetworkSettings.Ports['3001/tcp'][0].HostIp = '0.0.0.0'); bad(c => c.NetworkSettings.Ports['3001/tcp'][0].HostPort = '3101');
  bad(c => c.NetworkSettings.Ports['5432/tcp'] = [{ HostIp: '127.0.0.1', HostPort: '5432' }]);
  bad(c => delete c.Config.Labels['vn.tutienpixel.disposable-capacity-lab']); bad(c => c.Config.Labels['vn.tutienpixel.binary-sha256'] = 'unknown');
});

test('scale2 cache cannot cross container identity or duplicate native identities', () => {
  const cache = { version: 2, labOrigin: 'http://127.0.0.1:3181', labId: fixtureLabId, accounts: [{ username: 'lab_test_1', name: 'LabOne', token: 'tok_one' }] };
  assert.equal(validateAccountCache(cache, cache.labOrigin, fixtureLabId).length, 1);
  assert.throws(() => validateAccountCache(cache, cache.labOrigin, 'e'.repeat(64)));
  assert.throws(() => validateAccountCache({ ...cache, accounts: [...cache.accounts, ...cache.accounts] }, cache.labOrigin, fixtureLabId));
});

test('recovered snapshot outages over two seconds stay latched, including equal/stale resync traffic', () => {
  const metrics = freshMetrics(), player = new Player({}, 0, { routeGeometry: fixtureGeometry,}, () => metrics);
  player.selfId = 'self'; player.mapId = 'thanh_truc_lam'; player.ep = 1; player.ready = true;
  const emit = packet => player.onMessage(JSON.stringify(packet));
  const full = { op: 'snap2', full: true, ep: 1, sq: 1, t: 1000, pf: [{ id: 'self', x: 10, y: 10, hp: 100 }], ef: [] };
  emit(full); player.lastSnap = performance.now() - 2100;
  emit({ ...full, sq: 2, t: 1100 });
  const recovered = player.snapshotSummary(metrics, performance.now());
  assert.ok(recovered.currentAgeMs < 100); assert.ok(recovered.maxAgeMs >= 2100); assert.ok(metrics.maxSnapshotAgeMs >= 2100);
  player.lastSnap = performance.now() - 2200; const lastProgress = player.lastSnap;
  emit({ ...full, sq: 2, t: 1200 }); emit({ ...full, sq: 3, ep: 0, t: 1300 });
  assert.equal(player.lastSnap, lastProgress, 'equal-sequence full and stale-epoch packets never refresh freshness');
  assert.ok(player.snapshotSummary(metrics, performance.now()).maxAgeMs >= 2200);
  const good = goodStage(); good.clientSnapshots[0] = recovered; good.maxSnapshotAgeMs = metrics.maxSnapshotAgeMs;
  assert.ok(stageVerdict(good, { maxRtt: 200, maxGap: 150 }).reasons.includes('snapshot_age_over_2s'), 'healthy p95/mean rate cannot erase a recovered individual outage');
});

test('per-room gameplay evidence rejects one frozen/noncombat room despite healthy aggregates', () => {
  const room = { readyClientMs: 10000, downedClientMs: 0, movesSent: 100, attacksSent: 10, ownEnemyHits: 10, authoritativePositionChanges: 5 };
  const good = { ...goodStage(), ownEnemyHits: 20, expectedRoomDistribution: { 'thanh_truc_lam:1': 50, 'thanh_truc_lam:2': 50 },
    roomDistribution: { 'thanh_truc_lam:1': 50, 'thanh_truc_lam:2': 50 }, roomProgress: { 'thanh_truc_lam:1': { ...room }, 'thanh_truc_lam:2': { ...room } } };
  const thresholds = { combat: true, maxRtt: 200, maxGap: 150 };
  assert.equal(stageVerdict(good, thresholds).pass, true);
  for (const change of [{ ownEnemyHits: 0 }, { authoritativePositionChanges: 0 }, { movesSent: 0 }, { downedClientMs: 1001 }]) {
    const bad = { ...good, roomProgress: { ...good.roomProgress, 'thanh_truc_lam:2': { ...room, ...change } } };
    assert.ok(stageVerdict(bad, thresholds).reasons.includes('room_gameplay_progress_missing'));
  }
  const badDistribution = { ...good, roomDistribution: { 'thanh_truc_lam:1': 100 } };
  assert.ok(stageVerdict(badDistribution, thresholds).reasons.includes('native_room_distribution_mismatch'));
  const idleMinority = { ...good, clientActions: good.clientActions.map((a, i) => i === 1 ? { ...a, movesSent: 0 } : a) };
  assert.ok(stageVerdict(idleMinority, thresholds).reasons.includes('client_action_progress_missing'));
});

test('prepare-only creates and authenticates every native character before any stage or gameplay input', async t => {
  const previousFetch = globalThis.fetch, previousWebSocket = globalThis.WebSocket;
  const directory = await mkdtemp(join(tmpdir(), 'pixel-scale2-preparation-')); t.after(() => rm(directory, { recursive: true, force: true }));
  const sockets = [], characters = new Set(), events = []; let registered = 0, nextPlayer = 0;
  class PreparationSocket extends EventTarget {
    constructor() { super(); this.readyState = 0; this.id = `native-${nextPlayer++}`; sockets.push(this); queueMicrotask(() => { this.readyState = 1; this.dispatchEvent(new Event('open')); }); }
    emit(packet) { this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(packet) })); }
    send(raw) {
      const packet = JSON.parse(raw); events.push(packet.op);
      if (packet.op === 'hello') { this.token = packet.token; queueMicrotask(() => this.emit({ op: 'welcome', selfId: this.id, hasChar: false })); }
      else if (packet.op === 'create_char') {
        assert.match(packet.appearance.name, /^Lab/); characters.add(this.token);
        queueMicrotask(() => this.emit({ op: 'map', mapId: 'thanh_truc_lam', soKhu: 5, khu: 1, ep: 1, x: 100, y: 100 }));
        this.timer = setTimeout(() => this.emit({ op: 'snap2', full: true, ep: 1, sq: 1, t: Date.now(), pf: [{ id: this.id, x: 100, y: 100, hp: 100 }], ef: [] }), 5);
      } else assert.fail(`Unexpected gameplay input during preparation: ${packet.op}`);
    }
    close() { clearTimeout(this.timer); this.readyState = 3; this.dispatchEvent(new Event('close')); }
  }
  globalThis.WebSocket = PreparationSocket;
  globalThis.fetch = async (url, init) => {
    if (String(url).endsWith('/ready')) return new Response('{}', { status: 200 });
    const request = JSON.parse(init.body); assert.match(request.data.username, /^lab_/); registered++;
    return new Response(JSON.stringify({ access_token: `tok_prep_${registered}`, user: { id: `account-${registered}` } }), { status: 200 });
  };
  try {
    const cachePath = join(directory, 'accounts.json');
    const options = parseOptions(['--url', 'http://127.0.0.1:3181', '--lab-ack', 'disposable', '--stages', '1', '--stored-accounts', '2', '--prepare-only', 'true', '--signup-rate', '20', '--accounts', cachePath]);
    const report = await run(options, { readRouteCatalog: async () => fixtureGeometry, inspectLab: async () => ({ id: fixtureLabId }), readPopulation: async () => ({ ...population(registered), accountCharacters: characters.size, characters: characters.size }) });
    assert.equal(report.status, 'prepared'); assert.equal(report.setupOnly, true); assert.deepEqual(report.stages, []);
    assert.equal(registered, 2); assert.equal(characters.size, 2); assert.equal(sockets.length, 2); assert.ok(sockets.every(socket => socket.readyState === 3));
    assert.deepEqual(report.setup.nativePreparation, { authenticatedCharacters: 2, createdCharacterRequests: 2 });
    assert.deepEqual(report.setup.storedPopulation, population(2)); assert.deepEqual(report.finalStoredPopulation, population(2));
    assert.deepEqual(events, ['hello', 'create_char', 'hello', 'create_char']);
    const cache = JSON.parse(await readFile(cachePath, 'utf8'));
    assert.equal(cache.labId, fixtureLabId); assert.equal(cache.version, 2); assert.equal(cache.accounts.length, 2);
    assert.equal(cache.nativePreparationCompleted, true);
    assert.equal((await stat(cachePath)).mode & 0o777, 0o600);
    const resumed = await run(options, { readRouteCatalog: async () => fixtureGeometry, inspectLab: async () => ({ id: fixtureLabId }), readPopulation: async () => population(2) });
    assert.equal(resumed.status, 'prepared'); assert.equal(resumed.setup.nativePreparation.skipped, true);
    assert.equal(resumed.setup.nativePreparation.sqlVerifiedCharacters, 2); assert.equal(sockets.length, 2); assert.equal(registered, 2);
    assert.equal(events.length, 4, 'SQL-verified prepared cache does not repeat any native preparation connections');
    const tampered = await run(options, { readRouteCatalog: async () => fixtureGeometry, inspectLab: async () => ({ id: fixtureLabId }), readPopulation: async () => ({ ...population(2), characters: 1 }) });
    assert.equal(tampered.status, 'error'); assert.deepEqual(tampered.stages, []); assert.match(tampered.error, /exactly 2/);
  } finally { for (const socket of sockets) socket.close(); globalThis.fetch = previousFetch; globalThis.WebSocket = previousWebSocket; }
});
