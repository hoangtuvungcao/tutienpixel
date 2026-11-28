#!/usr/bin/env node
import { readFile, writeFile, rename } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { performance } from 'node:perf_hooks';
import { fetchLabRequest, Histogram, choosePveIntent, parseOptions, sampleCgroup, sleep, stageVerdict, summarizeResources, validateAccountCache } from './load-test-lib.mjs';

const usage = `Disposable Tu Tien Pixel capacity lab (Node 22+, or Node 20 --experimental-websocket)
node --experimental-websocket scripts/load-test.mjs --url http://127.0.0.1:3181 --lab-ack disposable \\
  --scenario hotspot --stages 50,100,200,400,800 --duration 90 --warmup 5 \\
  --accounts /tmp/tutien-lab-accounts.json --out /tmp/tutien-hotspot.json

--scenario hotspot|distributed  Same starter room or spread over --rooms 5 native channels.
--accounts PATH                Origin-bound lab token cache; fresh missing accounts are signed up BEFORE gameplay measurement.
--connect-rate 10              Paced joins/sec. --signup-rate 4 is separate sequential account preparation.
--move-hz 10 --ping-hz 1 --attack-hz 1 --combat true
--enemy-types sau_truc,son_chuot Restrict PvE targets to these actual snapshot enemy types.
--max-rtt 200 --max-gap 150     Local-lab p95 thresholds in milliseconds.
--min-snapshot-hz 9            Minimum sustained snapshots/sec for EVERY client.
--stop-on-fail true            Stop after first failed/driver-limited stage.
--cgroup-path PATH             Optional readable cgroup-v2 directory (server+database).
Never target development/live data. Account creation and combat persist in the disposable lab only.`;

export function freshMetrics() {
  return { pingRtt: new Histogram(), snapshotGap: new Histogram(), serverTickGap: new Histogram(), eventLoopLag: new Histogram(), bytesReceived: 0, packets: 0, snapshots: 0, fullSnapshots: 0, deltaSnapshots: 0, repeatedFullSnapshots: 0, staleSnapshots: 0, snapshotApplyErrors: 0, snapshotWaitingForResync: 0, resyncRequests: 0, resyncRecovered: 0, snapshotErrorExamples: [], pingsSent: 0, pongs: 0, movesSent: 0, attacksSent: 0, hazardAvoidanceMoves: 0, selfAttackAnimations: 0, ownEnemyHits: 0, ownKills: 0, hpDecreases: 0, hpIncreases: 0, deaths: 0, revivesSent: 0, mapTransfers: 0, mapTransferExamples: [], mapResidenceClientMs: {}, initialMapResidenceClientMs: 0, readyClientMs: 0, downedClientMs: 0, statePackets: 0, stateReasons: {}, movementCorrections: 0, serverErrors: 0, parseErrors: 0, dropped: 0, droppedExamples: [], errorExamples: [], seqGaps: 0 };
}

export class Player {
  constructor(account, index, options, getMetrics) {
    Object.assign(this, { account, index, options, getMetrics, ready: false, closing: false, x: 0, y: 0, ep: 1, khu: 1, mapId: null, enemies: [], snapshots: 0, downed: false });
    this.pendingPings = new Map(); this.waiters = new Set(); this.started = performance.now();
    this.resetSnapshots();
    this.nextMove = this.started + (index % 10) * 10; this.nextPing = this.started + (index % 20) * 50; this.nextAttack = this.started + (index % 10) * 100;
  }
  send(packet) {
    if (this.ws?.readyState !== 1) return false;
    try { this.ws.send(JSON.stringify(packet)); return true; } catch { return false; }
  }
  resetSnapshots() {
    this.snapshotPlayers = new Map(); this.snapshotEnemies = new Map(); this.snapshotSq = -1; this.resyncPending = false;
  }
  pingMetrics(metrics) {
    if (this.measuredPings?.metrics !== metrics) this.measuredPings = { metrics, sent: 0, pongs: 0, maxPendingAgeMs: 0 };
    return this.measuredPings;
  }
  pingSummary(metrics, now) {
    const measured = this.pingMetrics(metrics); let pending = 0, oldestPendingMs = 0;
    for (const request of this.pendingPings.values()) {
      const age = Math.max(0, now - request.at);
      oldestPendingMs = Math.max(oldestPendingMs, age);
      if (request.metrics === metrics) pending++;
    }
    measured.maxPendingAgeMs = Math.max(measured.maxPendingAgeMs, oldestPendingMs);
    return { client: this.index, sent: measured.sent, pongs: measured.pongs, pending, oldestPendingMs, maxPendingAgeMs: measured.maxPendingAgeMs,
      completionFractionWithOneInFlight: measured.sent ? Math.min(1, (measured.pongs + Math.min(1, pending)) / measured.sent) : 0 };
  }
  applySnapshot(packet, metrics) {
    if (packet.ep != null && packet.ep !== this.ep) { metrics.staleSnapshots++; return false; }
    const fail = why => {
      metrics.snapshotApplyErrors++;
      if (metrics.snapshotErrorExamples.length < 8) metrics.snapshotErrorExamples.push({ client: this.index, why, sq: packet.sq, expected: this.snapshotSq + 1, ep: packet.ep });
      if (!this.resyncPending) { this.resyncPending = true; metrics.resyncRequests++; this.send({ op: 'resync' }); }
      return false;
    };
    if (!Number.isSafeInteger(packet.sq) || packet.sq < 0 || !Number.isFinite(packet.t) || packet.t < 0) return fail('invalid_sequence_or_time');
    if (packet.sq < this.snapshotSq) return fail('backwards_sequence');
    if (packet.full && (!Array.isArray(packet.pf) || !Array.isArray(packet.ef))) return fail('incomplete_full_snapshot');
    if (!packet.full && this.resyncPending) { metrics.snapshotWaitingForResync++; return false; }
    if (!packet.full && (this.snapshotSq < 0 || packet.sq !== this.snapshotSq + 1)) return fail(this.snapshotSq < 0 ? 'missing_full_baseline' : 'sequence_gap');
    for (const key of ['pf', 'ef', 'p', 'e', 'gp', 'ge']) if (packet[key] !== undefined && !Array.isArray(packet[key])) return fail(`invalid_${key}`);
    const players = packet.full ? new Map() : this.snapshotPlayers;
    const enemies = packet.full ? new Map() : this.snapshotEnemies;
    // Match native SnapDelta preflight across BOTH maps before changing either.
    const unknownPatch = (map, patches = [], removed = [], added = []) => {
      const additions = new Set(added.map(entity => entity.id)), removals = new Set(removed);
      return patches.find(patch => !additions.has(patch.id) && (!map.has(patch.id) || removals.has(patch.id)));
    };
    const unknown = unknownPatch(players, packet.p, packet.gp, packet.pf) ?? unknownPatch(enemies, packet.e, packet.ge, packet.ef);
    if (unknown) return fail(`unknown_entity:${unknown.id}`);
    // Native full snapshots contain every room player except hidden tam_ma
    // ghosts. Validate self before mutating a delta's existing baseline.
    const containsSelf = players.has(this.selfId) && !(packet.gp ?? []).includes(this.selfId)
      || (packet.pf ?? []).some(player => player.id === this.selfId);
    if (this.selfId && this.mapId !== 'tam_ma' && !containsSelf) return fail('missing_self');
    const apply = (map, added = [], patches = [], removed = []) => {
      for (const id of removed) map.delete(id);
      for (const entity of added) map.set(entity.id, entity);
      for (const patch of patches) {
        const next = { ...map.get(patch.id) };
        for (const [key, value] of Object.entries(patch)) if (value === null) delete next[key]; else next[key] = value;
        map.set(patch.id, next);
      }
    };
    apply(players, packet.pf, packet.p, packet.gp); apply(enemies, packet.ef, packet.e, packet.ge);
    this.snapshotPlayers = players; this.snapshotEnemies = enemies; this.snapshotSq = packet.sq;
    if (packet.full) { metrics.fullSnapshots++; if (this.resyncPending) metrics.resyncRecovered++; this.resyncPending = false; }
    else metrics.deltaSnapshots++;
    return true;
  }
  waitFor(predicate, description) {
    return new Promise((resolve, reject) => {
      const waiter = { predicate, resolve, reject, timer: setTimeout(() => { this.waiters.delete(waiter); reject(new Error(`Client ${this.index}: ${description} timed out`)); }, this.options.timeout * 1000) };
      this.waiters.add(waiter);
    });
  }
  async connect() {
    this.ws = new WebSocket(this.options.origin.replace('http:', 'ws:') + '/');
    this.ws.addEventListener('message', event => this.onMessage(event.data));
    this.ws.addEventListener('error', () => { this.lastError = 'websocket_error'; });
    this.ws.addEventListener('close', event => {
      const m = this.getMetrics();
      if (!this.closing && this.ready) { m.dropped++; if (m.droppedExamples.length < 8) m.droppedExamples.push({ client: this.index, code: event.code, reason: event.reason || this.lastError || '' }); }
      this.ready = false;
      for (const waiter of this.waiters) { clearTimeout(waiter.timer); waiter.reject(new Error(`Client ${this.index} socket closed (${event.code})`)); }
      this.waiters.clear();
    });
    await new Promise((resolve, reject) => {
      const timer = setTimeout(() => { this.ws.close(); reject(new Error(`Client ${this.index} connect timed out`)); }, this.options.timeout * 1000);
      this.ws.addEventListener('open', () => { clearTimeout(timer); resolve(); }, { once: true });
      this.ws.addEventListener('error', () => { clearTimeout(timer); reject(new Error(`Client ${this.index} connect failed`)); }, { once: true });
    });
    const welcomePromise = this.waitFor(p => p.op === 'welcome', 'welcome');
    const mapPromise = this.waitFor(p => p.op === 'map', 'initial map');
    // Attach a rejection handler immediately, even if welcome fails first.
    mapPromise.catch(() => {});
    this.send({ op: 'hello', token: this.account.token });
    const welcome = await welcomePromise;
    this.selfId = welcome.selfId;
    if (!welcome.hasChar) this.send({ op: 'create_char', appearance: { name: this.account.name, gender: 'male', outfit: 'nam_luyen_khi_thanh_van' } });
    const initialMap = await mapPromise;
    if (this.options.scenario === 'distributed' && Number.isInteger(initialMap.soKhu) && this.options.rooms > initialMap.soKhu) {
      throw new Error(`Client ${this.index}: requested ${this.options.rooms} channels but ${initialMap.mapId} supports ${initialMap.soKhu}`);
    }
    const targetKhu = this.options.scenario === 'distributed' ? this.index % this.options.rooms + 1 : 1;
    if (targetKhu !== this.khu) {
      const transferred = this.waitFor(p => p.op === 'map' && p.khu === targetKhu, 'channel transfer');
      this.send({ op: 'khu', act: 'chon', khu: targetKhu }); await transferred;
    }
    const snapshot = this.waitFor(p => p.op === 'snap2' && p.ep === this.ep, 'active snapshot');
    await snapshot;
    this.anchor = { x: this.x, y: this.y }; this.ready = true;
  }
  onMessage(raw) {
    const m = this.getMetrics(); m.packets++; m.bytesReceived += typeof raw === 'string' ? Buffer.byteLength(raw) : raw.byteLength ?? 0;
    let p;
    try { p = JSON.parse(raw); } catch { m.parseErrors++; return; }
    const now = performance.now();
    if (p.op === 'err') {
      m.serverErrors++; if (m.errorExamples.length < 8) m.errorExamples.push({ client: this.index, code: p.code, message: p.msg });
      for (const waiter of this.waiters) { clearTimeout(waiter.timer); waiter.reject(new Error(`Client ${this.index}: ${p.code ?? p.msg ?? 'server error'}`)); }
      this.waiters.clear();
    }
    if (p.op === 'map') {
      if (this.mapId) { m.mapTransfers++; if (m.mapTransferExamples.length < 8) m.mapTransferExamples.push({ client: this.index, from: `${this.mapId}:${this.khu}`, to: `${p.mapId}:${p.khu}` }); }
      this.initialMap ??= p.mapId;
      this.mapId = p.mapId; this.khu = p.khu; this.ep = p.ep; this.x = p.x; this.y = p.y; this.enemies = p.e ?? []; this.lastSq = null; this.lastSnap = null; this.lastServerT = null;
      this.resetSnapshots();
    }
    if (p.op === 'down') { m.deaths++; this.downed = true; }
    if (p.op === 'you') { if (Number.isFinite(p.x)) this.x = p.x; if (Number.isFinite(p.y)) this.y = p.y; if (p.dn !== undefined) this.downed = !!p.dn; if (p.fix) m.movementCorrections++; }
    if (p.op === 'leave') this.snapshotPlayers.delete(p.id);
    if (p.op === 'snap2') {
      const previousSq = this.snapshotSq;
      if (!this.applySnapshot(p, m)) return;
      // Native resync can legally rebase a full snapshot at the current sq.
      // It restores state but is not a new simulation tick or freshness proof.
      if (p.sq > previousSq) {
        if (this.lastSq != null && p.sq > this.lastSq + 1) m.seqGaps += p.sq - this.lastSq - 1;
        this.lastSq = p.sq;
        if (this.lastSnap != null) m.snapshotGap.add(now - this.lastSnap);
        if (this.lastServerT != null && p.t >= this.lastServerT) m.serverTickGap.add(p.t - this.lastServerT);
        this.lastSnap = now; this.lastServerT = p.t; this.snapshots++; m.snapshots++;
      } else m.repeatedFullSnapshots++;
      this.enemies = [...this.snapshotEnemies.values()];
      const self = this.snapshotPlayers.get(this.selfId);
      if (self) { this.x = self.x; this.y = self.y; this.downed = self.hp <= 0;
        if (this.hp !== undefined) { if (self.hp < this.hp) m.hpDecreases++; if (self.hp > this.hp) m.hpIncreases++; }
        this.hp = self.hp;
      }
    }
    if (p.op === 'pong' && this.pendingPings.has(p.t)) {
      const request = this.pendingPings.get(p.t);
      this.pingSummary(m, now);
      // Late ramp/previous-stage responses cannot inflate this stage's replies.
      if (request.metrics === m) { m.pingRtt.add(now - request.at); m.pongs++; this.pingMetrics(m).pongs++; }
      this.pendingPings.delete(p.t);
    }
    if (p.op === 'act' && p.k === 'attack' && p.id === this.selfId) m.selfAttackAnimations++;
    if (p.op === 'hit' && !p.pl && p.by === this.selfId) m.ownEnemyHits++;
    if (p.op === 'kill' && p.by === this.selfId) m.ownKills++;
    if (p.op === 'state') { m.statePackets++; const reason = String(p.reason ?? 'unspecified'); m.stateReasons[reason] = (m.stateReasons[reason] ?? 0) + 1; }
    for (const waiter of this.waiters) if (waiter.predicate(p)) { clearTimeout(waiter.timer); this.waiters.delete(waiter); waiter.resolve(p); }
  }
  step(now) {
    const elapsed = this.lastStep === undefined ? 0 : Math.max(0, now - this.lastStep); this.lastStep = now;
    if (!this.ready || this.ws.readyState !== 1) return;
    const m = this.getMetrics();
    this.pingSummary(m, now);
    m.readyClientMs += elapsed;
    const room = `${this.mapId}:${this.khu}`; m.mapResidenceClientMs[room] = (m.mapResidenceClientMs[room] ?? 0) + elapsed;
    if (this.mapId === this.initialMap) m.initialMapResidenceClientMs += elapsed;
    if (this.downed) m.downedClientMs += elapsed;
    if (now >= this.nextPing) {
      this.pingSequence = (this.pingSequence ?? 0) + 1;
      const t = `${this.index}:${this.pingSequence}`;
      this.pendingPings.set(t, { at: now, metrics: m }); m.pingsSent++; this.pingMetrics(m).sent++; this.send({ op: 'ping', t }); this.nextPing = Math.max(this.nextPing + 1000 / this.options.pingHz, now);
      // Age is latched above before bounded cleanup, so old lost requests can
      // never disappear from the quality gate merely by timing out locally.
      for (const [key, request] of this.pendingPings) if (now - request.at > 60000) this.pendingPings.delete(key);
    }
    if (this.downed) {
      if (now > (this.nextRevive ?? 0)) { this.send({ op: 'revive', mode: 'home' }); m.revivesSent++; this.nextRevive = now + 10000; }
      return;
    }
    const intent = this.options.combat ? choosePveIntent(this.enemies, this.x, this.y, this.options.enemyTypes) : {};
    const enemy = intent.enemy;
    if (now >= this.nextMove) {
      const angle = now / 4000 + this.index;
      const target = intent.escape ?? enemy ?? { x: this.anchor.x + Math.cos(angle) * 55, y: this.anchor.y + Math.sin(angle) * 55 };
      const dx = target.x - this.x, dy = target.y - this.y, d = Math.hypot(dx, dy);
      const step = Math.min(100 / this.options.moveHz, Math.max(0, d - (enemy ? 24 : 0)));
      if (d > 0) { this.x = Math.max(16, this.x + dx / d * step); this.y = Math.max(16, this.y + dy / d * step); }
      const dir = Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 2 : 1) : (dy > 0 ? 0 : 3);
      this.send({ op: 'move', x: this.x, y: this.y, dir, st: step ? 'walk' : 'idle' }); m.movesSent++; this.nextMove = Math.max(this.nextMove + 1000 / this.options.moveHz, now);
      if (intent.avoidingHazard) m.hazardAvoidanceMoves++;
    }
    if (this.options.combat && now >= this.nextAttack) {
      // Only explicit server-advertised enemy IDs: never target another player.
      if (enemy) { this.send({ op: 'attack', targetId: enemy.id, ep: this.ep }); m.attacksSent++; }
      this.nextAttack = Math.max(this.nextAttack + 1000 / this.options.attackHz, now);
    }
  }
  close() { this.closing = true; this.ready = false; for (const waiter of this.waiters) clearTimeout(waiter.timer); this.waiters.clear(); if (this.ws?.readyState < 2) this.ws.close(1000, 'lab complete'); }
}

export async function run(options) {
  if (typeof WebSocket !== 'function') throw new Error('Use Node 22+, or node --experimental-websocket scripts/load-test.mjs on Node 20.');
  let metrics = freshMetrics(); const players = []; const resources = []; const startedAt = new Date().toISOString();
  const report = { version: 1, startedAt, options, setup: {}, stages: [], resources, resourceErrors: [], notes: ['Synthetic real WebSocket players; excludes browser rendering/GPU/FPS and internet latency.', 'Signup/account setup is outside steady-state stages. Hotspot full-room fanout differs from distributed channels.', 'No finite ramp proves an absolute maximum. Capacity is highest sustained passing tested stage.'] };
  let driverTimer, sampleTimer, interrupted = false, samplePending;
  const sample = () => {
    if (!options.cgroup) return Promise.resolve();
    if (samplePending) return samplePending;
    samplePending = (async () => {
      try {
        const value = await sampleCgroup(options.cgroup);
        if (!value) throw new Error('Missing cgroup resource sample');
        resources.push(value);
      } catch (error) { report.resourceError = error.message; report.resourceErrors.push({ at: Date.now(), message: error.message }); }
      finally { samplePending = undefined; }
    })();
    return samplePending;
  };
  const onSignal = () => { interrupted = true; }; process.on('SIGINT', onSignal); process.on('SIGTERM', onSignal);
  const save = async () => { if (options.out) await writeFile(options.out, JSON.stringify(report, null, 2) + '\n'); };
  try {
    const readyResponse = await fetchLabRequest(options.origin, '/ready', { signal: AbortSignal.timeout(options.timeout * 1000) });
    if (!readyResponse.ok) throw new Error(`Lab readiness HTTP ${readyResponse.status}`);
    const setupAt = performance.now(); let accounts = [];
    if (options.accountsPath) {
      try { accounts = validateAccountCache(JSON.parse(await readFile(options.accountsPath, 'utf8')), options.origin); }
      catch (error) { if (error.code !== 'ENOENT') throw error; }
    }
    report.setup.cachedAccounts = accounts.length; report.setup.signupLatencies = [];
    const runId = Date.now().toString(36);
    const prepareAccounts = async target => { const prepareAt = performance.now(); while (accounts.length < target) {
      if (interrupted) throw new Error('Interrupted during account preparation');
      const i = accounts.length, username = `lab_${runId}_${i}`, name = `Lab${i.toString(36)}${runId.slice(-4)}`;
      const requestAt = performance.now();
      const response = await fetchLabRequest(options.origin, '/auth/v1/signup', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ email: `${username}@test.invalid`, password: `Lab-${runId}-password`, data: { username, guest: false } }), signal: AbortSignal.timeout(options.timeout * 1000) });
      const body = await response.json();
      if (!response.ok || typeof body.access_token !== 'string') throw new Error(`Lab signup ${i} failed HTTP ${response.status}: ${JSON.stringify(body).slice(0, 200)}`);
      report.setup.signupLatencies.push(Math.round(performance.now() - requestAt));
      accounts.push({ username, name, token: body.access_token, userId: body.user?.id });
      if (options.accountsPath) { const temp = `${options.accountsPath}.tmp`; await writeFile(temp, JSON.stringify({ version: 1, labOrigin: options.origin, accounts }, null, 2), { mode: 0o600 }); await rename(temp, options.accountsPath); }
      if (accounts.length % 50 === 0) process.stderr.write(`Prepared ${accounts.length}/${target} isolated lab accounts\n`);
      await sleep(Math.max(0, 1000 / options.signupRate - (performance.now() - requestAt)));
    } return +((performance.now() - prepareAt) / 1000).toFixed(2); };
    report.setup.accountPreparationSeconds = 0;
    let expected = performance.now() + 50;
    driverTimer = setInterval(() => { const now = performance.now(); metrics.eventLoopLag.add(Math.max(0, now - expected)); expected = now + 50; for (const player of players) player.step(now); }, 50);
    await sample(); sampleTimer = setInterval(sample, 1000);
    for (const target of options.stages) {
      if (interrupted) throw new Error('Interrupted');
      report.setup.accountPreparationSeconds += await prepareAccounts(target);
      metrics = freshMetrics(); const rampAt = performance.now(); const admissionErrors = [];
      while (players.length < target) {
        if (interrupted) throw new Error('Interrupted during ramp');
        const at = performance.now(); const player = new Player(accounts[players.length], players.length, options, () => metrics); players.push(player);
        try { await player.connect(); } catch (error) { admissionErrors.push(error.message); player.close(); break; }
        await sleep(Math.max(0, 1000 / options.connectRate - (performance.now() - at)));
      }
      const ramp = { seconds: +((performance.now() - rampAt) / 1000).toFixed(2), serverErrors: metrics.serverErrors, dropped: metrics.dropped, admissionErrors };
      if (options.warmup) await sleep(options.warmup * 1000);
      ramp.warmupSeconds = options.warmup;
      ramp.serverErrors = metrics.serverErrors; ramp.dropped = metrics.dropped;
      ramp.errorExamples = metrics.errorExamples;
      await sample();
      const begin = performance.now(), cpuBefore = process.cpuUsage(), resourceStartIndex = Math.max(0, resources.length - 1);
      const base = players.map(p => p.snapshots); metrics = freshMetrics();
      for (const player of players) player.lastStep = begin;
      process.stderr.write(`Measure ${options.scenario}: target=${target}, ready=${players.filter(p => p.ready).length}, ${options.duration}s\n`);
      for (let seconds = 0; seconds < options.duration && !interrupted; seconds++) await sleep(Math.min(1000, (options.duration - seconds) * 1000));
      const elapsed = (performance.now() - begin) / 1000, cpu = process.cpuUsage(cpuBefore), now = performance.now();
      const rates = players.map((p, i) => (p.snapshots - base[i]) / elapsed);
      const roomDistribution = {}; for (const player of players) if (player.ready) { const key = `${player.mapId}:${player.khu}`; roomDistribution[key] = (roomDistribution[key] ?? 0) + 1; }
      const result = { target, totalRegisteredAccounts: accounts.length, ready: players.filter(p => p.ready).length, durationSeconds: +elapsed.toFixed(3), ramp, ...metrics,
        pingRtt: metrics.pingRtt.summary(), snapshotGap: metrics.snapshotGap.summary(), serverTickGap: metrics.serverTickGap.summary(), eventLoopLag: metrics.eventLoopLag.summary(),
        minClientSnapshotHz: +Math.min(...rates).toFixed(3), meanClientSnapshotHz: +(rates.reduce((a, b) => a + b, 0) / rates.length).toFixed(3),
        stalledClients: players.filter(p => p.ready && (!p.lastSnap || now - p.lastSnap > 2000)).length,
        pendingPings: players.reduce((n, p) => n + p.pendingPings.size, 0), clientPings: players.map(p => p.pingSummary(metrics, now)), roomDistribution,
        driverCpuCores: +((cpu.user + cpu.system) / 1e6 / elapsed).toFixed(3), driverRssBytes: process.memoryUsage().rss,
        receiveMbps: +(metrics.bytesReceived * 8 / 1e6 / elapsed).toFixed(3), resourceStartIndex, resourceEndIndex: resources.length,
        resources: null, resourceMonitoringRequested: !!options.cgroup,
        workload: { combatRequested: options.combat, enemyTypes: options.enemyTypes ?? null, authoritativeEnemyHitsVerified: metrics.ownEnemyHits > 0, authoritativeKillsVerified: metrics.ownKills > 0, hpChangesVerified: metrics.hpDecreases + metrics.hpIncreases > 0,
          initialMapResidenceFraction: metrics.readyClientMs ? metrics.initialMapResidenceClientMs / metrics.readyClientMs : null,
          downedClientFraction: metrics.readyClientMs ? metrics.downedClientMs / metrics.readyClientMs : null } };
      // Freeze gameplay counters before an asynchronous resource boundary read.
      metrics = freshMetrics();
      await sample();
      result.resources = summarizeResources(resources.slice(resourceStartIndex)); result.resourceEndIndex = resources.length;
      result.resourceErrors = report.resourceErrors.length; result.resourceError = report.resourceError;
      result.verdict = stageVerdict(result, options);
      if (admissionErrors.length) { result.verdict.pass = false; result.verdict.reasons.push('admission_failed'); }
      if (ramp.dropped || ramp.serverErrors) { result.verdict.pass = false; result.verdict.reasons.push('ramp_transport_errors'); }
      report.stages.push(result); await save();
      process.stderr.write(`Result ${target}: ${result.verdict.pass ? 'PASS' : 'FAIL'} ping p95=${result.pingRtt.p95}ms, snap p95=${result.snapshotGap.p95}ms, min=${result.minClientSnapshotHz}Hz, dropped=${result.dropped}, driver=${result.driverCpuCores}cpu ${JSON.stringify(result.verdict)}\n`);
      if (interrupted || (!result.verdict.pass && options.stopOnFail)) break;
    }
    report.interrupted = interrupted;
    report.setup.totalSecondsIncludingRamps = +((performance.now() - setupAt) / 1000 - report.stages.reduce((n, s) => n + s.durationSeconds, 0)).toFixed(2);
    report.highestPassingPlayers = Math.max(0, ...report.stages.filter(s => s.verdict.pass).map(s => s.target));
    report.firstFailingPlayers = report.stages.find(s => !s.verdict.pass)?.target ?? null;
    report.status = interrupted ? 'interrupted' : report.firstFailingPlayers ? 'threshold_reached' : 'all_tested_stages_passed';
  } catch (error) { report.status = interrupted ? 'interrupted' : 'error'; report.error = error.message; }
  finally {
    clearInterval(driverTimer); clearInterval(sampleTimer);
    // Drain a periodic read first: otherwise sample() could reuse a read of
    // memory.events begun before cleanup and miss an OOM caused by cleanup.
    await samplePending;
    for (const player of players) player.close();
    await sample();
    report.resourcesSummary = summarizeResources(resources);
    // Sampling errors and lifetime OOMs during ramps/setup/cleanup invalidate
    // capacity claims too, including a final event after a measured stage.
    if (options.cgroup) for (const stage of report.stages) {
      stage.resourceErrors = report.resourceErrors.length;
      stage.resourceError = report.resourceError;
      stage.cgroupLifetimeMemoryEvents = report.resourcesSummary?.memoryEventsLifetime;
      const checked = stageVerdict(stage, options);
      for (const reason of checked.reasons) if (!stage.verdict.reasons.includes(reason)) stage.verdict.reasons.push(reason);
      stage.verdict.pass = stage.verdict.pass && checked.pass;
    }
    process.off('SIGINT', onSignal); process.off('SIGTERM', onSignal);
    report.interrupted = interrupted;
    // A setup interruption at a later stage must not erase completed results.
    report.highestPassingPlayers = Math.max(0, ...report.stages.filter(s => s.verdict.pass).map(s => s.target));
    report.firstFailingPlayers = report.stages.find(s => !s.verdict.pass)?.target ?? null;
    if (report.status === 'all_tested_stages_passed' && report.firstFailingPlayers) report.status = 'threshold_reached';
    report.finishedAt = new Date().toISOString(); await save();
  }
  return report;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const options = parseOptions(process.argv.slice(2));
    if (options.help) process.stdout.write(usage + '\n');
    else { const report = await run(options); process.stdout.write(JSON.stringify(report, null, 2) + '\n'); process.exitCode = ['error', 'interrupted'].includes(report.status) ? 2 : report.firstFailingPlayers ? 1 : 0; }
  } catch (error) { process.stderr.write(error.message + '\n\n' + usage + '\n'); process.exitCode = 2; }
}
