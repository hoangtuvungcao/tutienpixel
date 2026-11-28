#!/usr/bin/env node
import { readFile, writeFile, rename } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { performance } from 'node:perf_hooks';
import { fetchLabRequest, Histogram, chooseSafePveIntent, advanceSafeMove, nativeStagePrecondition, readRouteCatalog, parseOptions, sampleCgroup, sleep, stageVerdict, summarizeResources, validateAccountCache, inspectPixelLab, readStoredPopulation, assertStoredPopulation } from './probe-pixel-scale2-safe-route-lib.mjs';

const usage = `Disposable Tu Tien Pixel capacity lab (Node 22+, or Node 20 --experimental-websocket)
node --experimental-websocket scripts/probe-pixel-scale2-safe-route.mjs --url http://127.0.0.1:3181 --lab-ack disposable \\
  --lab-name game2-pixel-scale2 --scenario distributed --rooms 5 --stages 50,100,200 --stored-accounts 200 --duration 30 --warmup 10 \\
  --accounts /tmp/tutien-lab-accounts.json --out /tmp/tutien-hotspot.json

--scenario hotspot|distributed  Same starter room or spread over --rooms 5 native channels.
--accounts PATH                Origin-bound lab token cache; fresh missing accounts are signed up BEFORE gameplay measurement.
--connect-rate 10              Paced joins/sec. --signup-rate 4 is separate sequential account preparation.
--move-hz 10 --ping-hz 1 --attack-hz 1 --combat true
--enemy-types sau_truc,son_chuot Restrict PvE targets to these actual snapshot enemy types.
--max-rtt 200 --max-gap 150     Local-lab p95 thresholds in milliseconds.
--min-snapshot-hz 9            Minimum sustained snapshots/sec for EVERY client.
--stop-on-fail true            Stop after first failed/driver-limited stage.
--stored-accounts 200          Fixed SQL-verified account AND character population prepared before the first stage.
--prepare-only true            Native signup/auth/create_char preparation with zero gameplay stages.
--lab-name NAME                Exact labelled disposable lab container; cgroup and binary verified automatically.
--cgroup-path PATH             Optional explicit cgroup; must match the verified container.
Never target development/live data. Account creation and combat persist in the disposable lab only.`;

export function freshMetrics() {
  return { pingRtt: new Histogram(), snapshotGap: new Histogram(), serverTickGap: new Histogram(), eventLoopLag: new Histogram(), maxSnapshotAgeMs: 0, roomProgress: {}, selfPositionChanges: 0, bytesReceived: 0, packets: 0, snapshots: 0, fullSnapshots: 0, deltaSnapshots: 0, repeatedFullSnapshots: 0, staleSnapshots: 0, snapshotApplyErrors: 0, snapshotWaitingForResync: 0, resyncRequests: 0, resyncRecovered: 0, snapshotErrorExamples: [], pingsSent: 0, pongs: 0, movesSent: 0, attacksSent: 0, hazardAvoidanceMoves: 0, routeBlockedMoves: 0, selfAttackAnimations: 0, ownEnemyHits: 0, ownKills: 0, hpDecreases: 0, hpIncreases: 0, deaths: 0, revivesSent: 0, mapTransfers: 0, mapTransferExamples: [], mapResidenceClientMs: {}, initialMapResidenceClientMs: 0, readyClientMs: 0, downedClientMs: 0, statePackets: 0, stateReasons: {}, movementCorrections: 0, serverErrors: 0, parseErrors: 0, dropped: 0, droppedExamples: [], errorExamples: [], seqGaps: 0 };
}

export class Player {
  constructor(account, index, options, getMetrics) {
    Object.assign(this, { account, index, options, getMetrics, ready: false, closing: false, x: 0, y: 0, ep: 1, khu: 1, mapId: null, enemies: [], snapshots: 0, downed: false });
    this.pendingPings = new Map(); this.waiters = new Set(); this.started = performance.now();
    this.resetSnapshots(); this.snapshotEpochStartedAt = this.started;
    this.nextMove = this.started + (index % 10) * 10; this.nextPing = this.started + (index % 20) * 50; this.nextAttack = this.started + (index % 10) * 100;
  }
  send(packet) {
    if (this.ws?.readyState !== 1) return false;
    try { this.ws.send(JSON.stringify(packet)); return true; } catch { return false; }
  }
  actionMetrics(metrics) {
    if (this.measuredActions?.metrics !== metrics) this.measuredActions = { metrics, movesSent: 0, attacksSent: 0, authoritativePositionChanges: 0 };
    return this.measuredActions;
  }
  roomProgress(metrics) {
    const room = `${this.mapId}:${this.khu}`;
    return metrics.roomProgress[room] ??= { readyClientMs: 0, downedClientMs: 0, movesSent: 0, attacksSent: 0, ownEnemyHits: 0, ownKills: 0, snapshots: 0, authoritativePositionChanges: 0 };
  }
  snapshotSummary(metrics, now) {
    if (this.measuredSnapshots?.metrics !== metrics) this.measuredSnapshots = { metrics, maxAgeMs: 0 };
    const ageMs = this.ready ? Math.max(0, now - (this.lastSnap ?? this.snapshotEpochStartedAt ?? now)) : 0;
    this.measuredSnapshots.maxAgeMs = Math.max(this.measuredSnapshots.maxAgeMs, ageMs);
    metrics.maxSnapshotAgeMs = Math.max(metrics.maxSnapshotAgeMs, this.measuredSnapshots.maxAgeMs);
    return { client: this.index, currentAgeMs: ageMs, maxAgeMs: this.measuredSnapshots.maxAgeMs };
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
    if (typeof welcome.selfId !== 'string' || typeof welcome.hasChar !== 'boolean') throw new Error(`Client ${this.index}: invalid native welcome`);
    this.selfId = welcome.selfId; this.welcomeHadChar = welcome.hasChar;
    if (!welcome.hasChar) this.send({ op: 'create_char', appearance: { name: this.account.name, gender: 'male', outfit: 'nam_luyen_khi_thanh_van' } });
    let initialMap = await mapPromise;
    if (initialMap.mapId === 'tan_vien') initialMap = await this.returnToNativeForest();
    if (initialMap.mapId !== (this.options.expectedMap ?? 'thanh_truc_lam') || !Number.isInteger(initialMap.soKhu) || initialMap.soKhu < 1
      || !Number.isInteger(initialMap.khu) || initialMap.khu < 1 || initialMap.khu > initialMap.soKhu) throw new Error(`Client ${this.index}: invalid/unexpected native starter map or channel`);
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
    if (this.mapId !== initialMap.mapId || this.khu !== targetKhu || this.snapshotSq < 0 || !this.snapshotPlayers.has(this.selfId)) throw new Error(`Client ${this.index}: requested native map/channel was not verified`);
    this.initialMap = initialMap.mapId; this.anchor = { x: this.x, y: this.y }; this.ready = true;
  }
  async returnToNativeForest() {
    const geometry = this.options.routeGeometry;
    if (!geometry || this.mapId !== 'tan_vien') throw new Error('Native return preparation requires the authoritative village catalog');
    if (this.snapshotSq < 0) await this.waitFor(p => p.op === 'snap2' && p.ep === this.ep, 'village return snapshot');
    const portals = geometry.village.portals.filter(p => p.toMap === this.options.expectedMap).map(p => ({ x: p.tx * 32 + 16, y: p.ty * 32 + 16 }));
    const portal = portals.sort((a, b) => Math.hypot(a.x-this.x,a.y-this.y)-Math.hypot(b.x-this.x,b.y-this.y))[0];
    if (!portal || this.downed) throw new Error('Native village return has no usable portal or character is downed');
    const before = { x: this.x, y: this.y }, deadline = performance.now() + this.options.timeout * 1000;
    let moves = 0;
    while (Math.hypot(portal.x-this.x,portal.y-this.y) > 96) {
      if (performance.now() > deadline || this.downed || this.mapId !== 'tan_vien') throw new Error('Native village walk-to-portal preparation failed');
      const dx = portal.x-this.x, dy = portal.y-this.y, d = Math.hypot(dx,dy), step = Math.min(10,d-80);
      this.send({ op: 'move', x: this.x+dx/d*step, y: this.y+dy/d*step, dir: Math.abs(dx)>Math.abs(dy)?(dx>0?2:1):(dy>0?0:3), st:'walk' }); moves++;
      await sleep(100); // Native authoritative snapshots, not a coordinate teleport.
    }
    const nativeMap = this.waitFor(p => p.op === 'map' && p.mapId === this.options.expectedMap, 'native forest return');
    this.send({ op:'enter', mapId:this.options.expectedMap, khu:1 });
    const result = await nativeMap;
    this.nativeReturn = { from:'tan_vien', to:result.mapId, moves, before, portal, at:new Date().toISOString() };
    return result;
  }
  onMessage(raw) {
    const m = this.getMetrics(); m.packets++; m.bytesReceived += typeof raw === 'string' ? Buffer.byteLength(raw) : raw.byteLength ?? 0;
    let p;
    try { p = JSON.parse(raw); } catch { m.parseErrors++; return; }
    const now = performance.now();
    this.snapshotSummary(m, now); // Latch age before any valid recovery refreshes lastSnap.
    if (p.op === 'err') {
      m.serverErrors++; if (m.errorExamples.length < 8) m.errorExamples.push({ client: this.index, code: p.code, message: p.msg });
      for (const waiter of this.waiters) { clearTimeout(waiter.timer); waiter.reject(new Error(`Client ${this.index}: ${p.code ?? p.msg ?? 'server error'}`)); }
      this.waiters.clear();
    }
    if (p.op === 'map') {
      if (this.mapId) { m.mapTransfers++; if (m.mapTransferExamples.length < 8) m.mapTransferExamples.push({ client: this.index, from: `${this.mapId}:${this.khu}`, to: `${p.mapId}:${p.khu}` }); }
      this.initialMap ??= p.mapId;
      this.mapId = p.mapId; this.khu = p.khu; this.ep = p.ep; this.x = p.x; this.y = p.y; this.enemies = p.e ?? []; this.lastSq = null; this.lastSnap = null; this.lastServerT = null; this.snapshotEpochStartedAt = now;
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
        this.lastSnap = now; this.lastServerT = p.t; this.snapshots++; m.snapshots++; this.roomProgress(m).snapshots++;
      } else m.repeatedFullSnapshots++;
      this.enemies = [...this.snapshotEnemies.values()];
      const self = this.snapshotPlayers.get(this.selfId);
      if (self) {
        if (this.authoritativePosition && Number.isFinite(self.x) && Number.isFinite(self.y)
          && Math.hypot(self.x - this.authoritativePosition.x, self.y - this.authoritativePosition.y) > .1) {
          this.actionMetrics(m).authoritativePositionChanges++; m.selfPositionChanges++; this.roomProgress(m).authoritativePositionChanges++;
        }
        if (Number.isFinite(self.x) && Number.isFinite(self.y)) this.authoritativePosition = { x: self.x, y: self.y };
        this.x = self.x; this.y = self.y; this.downed = self.hp <= 0;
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
    if (p.op === 'hit' && !p.pl && p.by === this.selfId) { m.ownEnemyHits++; this.roomProgress(m).ownEnemyHits++; }
    if (p.op === 'kill' && p.by === this.selfId) { m.ownKills++; this.roomProgress(m).ownKills++; }
    if (p.op === 'state') { m.statePackets++; const reason = String(p.reason ?? 'unspecified'); m.stateReasons[reason] = (m.stateReasons[reason] ?? 0) + 1; }
    for (const waiter of this.waiters) if (waiter.predicate(p)) { clearTimeout(waiter.timer); this.waiters.delete(waiter); waiter.resolve(p); }
  }
  step(now) {
    const elapsed = this.lastStep === undefined ? 0 : Math.max(0, now - this.lastStep); this.lastStep = now;
    if (!this.ready || this.ws.readyState !== 1) return;
    const m = this.getMetrics();
    this.pingSummary(m, now); this.snapshotSummary(m, now);
    this.roomProgress(m).readyClientMs += elapsed; if (this.downed) this.roomProgress(m).downedClientMs += elapsed;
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
    if (now < this.nextMove && (!this.options.combat || now < this.nextAttack)) return;
    let intent = this.plannedIntent;
    const currentEnemy = intent?.enemy ? this.enemies.find(e => e.id === intent.enemy.id && !e.d && e.hp > 0) : null;
    if (!intent || now - this.plannedAt >= 500 || intent.enemy && !currentEnemy
      || Math.hypot(intent.waypoint.x-this.x,intent.waypoint.y-this.y) < 3) {
      intent = chooseSafePveIntent(this.options.combat ? this.enemies : [], this.x, this.y, this.options.enemyTypes, this.options.routeGeometry, this.index, now);
      this.plannedIntent = intent; this.plannedAt = now;
    } else if (currentEnemy) {
      intent = { ...intent, enemy:currentEnemy, ...(intent.approachingEnemy ? {waypoint:currentEnemy} : {}) };
    }
    const enemy = intent.enemy;
    if (now >= this.nextMove) {
      const target = intent.waypoint;
      const dx = target.x - this.x, dy = target.y - this.y, d = Math.hypot(dx, dy);
      const moved = advanceSafeMove({ x:this.x, y:this.y }, target, 100 / this.options.moveHz, intent.approachingEnemy ? 24 : 0, this.options.routeGeometry, this.enemies, this.options.enemyTypes);
      const step = moved.step; this.x = moved.x; this.y = moved.y; if (moved.blocked) { m.routeBlockedMoves++; this.plannedIntent = null; }
      const dir = Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 2 : 1) : (dy > 0 ? 0 : 3);
      this.send({ op: 'move', x: this.x, y: this.y, dir, st: step ? 'walk' : 'idle' }); m.movesSent++; this.actionMetrics(m).movesSent++; this.roomProgress(m).movesSent++; this.nextMove = Math.max(this.nextMove + 1000 / this.options.moveHz, now);
      if (intent.avoidingHazard) m.hazardAvoidanceMoves++;
    }
    if (this.options.combat && now >= this.nextAttack) {
      // Only explicit server-advertised enemy IDs: never target another player.
      if (enemy) { this.send({ op: 'attack', targetId: enemy.id, ep: this.ep }); m.attacksSent++; this.actionMetrics(m).attacksSent++; this.roomProgress(m).attacksSent++; }
      this.nextAttack = Math.max(this.nextAttack + 1000 / this.options.attackHz, now);
    }
  }
  close() { this.closing = true; this.ready = false; for (const waiter of this.waiters) clearTimeout(waiter.timer); this.waiters.clear(); if (this.ws?.readyState < 2) this.ws.close(1000, 'lab complete'); }
}

export async function prepareNativeCharacters(accounts, options, getMetrics, interrupted = () => false) {
  let createdCharacterRequests = 0;
  for (let i = 0; i < accounts.length; i++) {
    if (interrupted()) throw new Error('Interrupted during native character preparation');
    const player = new Player(accounts[i], i, { ...options, scenario: 'hotspot', rooms: 1 }, getMetrics);
    try {
      await player.connect();
      if (!player.welcomeHadChar) createdCharacterRequests++;
    } finally {
      // Await the native close before preparing the next account, without any gameplay driver.
      if (player.ws && player.ws.readyState < 2) {
        await new Promise((resolve, reject) => {
          const timer = setTimeout(() => reject(new Error(`Client ${i}: preparation close timed out`)), Math.min(5000, options.timeout * 1000));
          player.ws.addEventListener('close', () => { clearTimeout(timer); resolve(); }, { once: true });
          player.close();
        });
      } else player.close();
    }
    if (interrupted()) throw new Error('Interrupted during native character preparation');
  }
  return { authenticatedCharacters: accounts.length, createdCharacterRequests };
}

export async function run(options, dependencies = {}) {
  if (typeof WebSocket !== 'function') throw new Error('Use Node 22+, or node --experimental-websocket scripts/probe-pixel-scale2-safe-route.mjs on Node 20.');
  let metrics = freshMetrics(); const players = []; const resources = []; const startedAt = new Date().toISOString();
  const report = { version: 3, phase: 'scale2-safe-route', startedAt, options, setup: {}, stages: [], resources, resourceErrors: [], notes: ['Distinct preventive portal/strong-guard safe-route variant; old failed reports and old runner are preserved. No native terrain/player separation or automatic-portal mechanism is invented. Same movement/attack clocks, room caps and original verdict guards.', 'Synthetic real WebSocket players; excludes browser rendering/GPU/FPS and internet latency.', 'Native preparation and SQL population checks are outside measured gameplay. One fixed account AND character population is retained across stages.', 'Per-client snapshot outages and pending pings over two seconds remain latched after recovery; gameplay progress is checked in every expected native room.', 'No finite ramp proves an absolute maximum. A 30-second ramp is exploratory; report a distinct longer confirmation separately.'] };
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
    const inspectLab = dependencies.inspectLab ?? inspectPixelLab;
    const readPopulation = dependencies.readPopulation ?? readStoredPopulation;
    const lab = await inspectLab(options); report.lab = lab;
    if (lab.cgroup) options = { ...options, cgroup: lab.cgroup };
    report.options = options;
    const routeGeometry = await (dependencies.readRouteCatalog ?? readRouteCatalog)(lab, options.expectedMap);
    report.setup.routeCatalog = { source:'authoritative lab PostgreSQL world_data', sha256:routeGeometry.sourceHash, mapId:routeGeometry.mapId, width:routeGeometry.width, height:routeGeometry.height, safeNodes:routeGeometry.nodes.length, circles:routeGeometry.circles };
    options = { ...options, routeGeometry };
    await sample(); sampleTimer = setInterval(sample, 1000);
    const readyResponse = await fetchLabRequest(options.origin, '/ready', { signal: AbortSignal.timeout(options.timeout * 1000) });
    if (!readyResponse.ok) throw new Error(`Lab readiness HTTP ${readyResponse.status}`);
    const setupAt = performance.now(); let accounts = [], cachedNativePreparationCompleted = false;
    if (options.accountsPath) {
      try { const cache = JSON.parse(await readFile(options.accountsPath, 'utf8')); accounts = validateAccountCache(cache, options.origin, lab.id); cachedNativePreparationCompleted = cache.nativePreparationCompleted === true; }
      catch (error) { if (error.code !== 'ENOENT') throw error; }
    }
    const writeCache = async nativePreparationCompleted => {
      if (!options.accountsPath) return;
      const temp = `${options.accountsPath}.tmp`;
      await writeFile(temp, JSON.stringify({ version: 2, labOrigin: options.origin, labId: lab.id, nativePreparationCompleted, accounts }, null, 2), { mode: 0o600 });
      await rename(temp, options.accountsPath);
    };
    if (accounts.length > options.storedAccounts) throw new Error('Cached population exceeds --stored-accounts; use a fresh labelled lab/cache.');
    report.setup.populationBeforePreparation = await readPopulation(lab);
    const before = report.setup.populationBeforePreparation;
    if (before.accounts !== accounts.length || before.labAccounts !== accounts.length || before.orphanCharacters !== 0) throw new Error('Stored lab accounts do not exactly match this container-bound cache.');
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
      await writeCache(false);
      if (accounts.length % 50 === 0) process.stderr.write(`Prepared ${accounts.length}/${target} isolated lab accounts\n`);
      await sleep(Math.max(0, 1000 / options.signupRate - (performance.now() - requestAt)));
    } return +((performance.now() - prepareAt) / 1000).toFixed(2); };
    report.setup.accountPreparationSeconds = await prepareAccounts(options.storedAccounts);
    const characterPreparationAt = performance.now(); metrics = freshMetrics();
    if (cachedNativePreparationCompleted && report.setup.cachedAccounts === options.storedAccounts) {
      assertStoredPopulation(before, options.storedAccounts);
      report.setup.nativePreparation = { authenticatedCharacters: 0, createdCharacterRequests: 0, skipped: true, sqlVerifiedCharacters: options.storedAccounts, reason: 'Container-bound cache records completed native preparation and exact SQL population remains verified.' };
    } else report.setup.nativePreparation = await prepareNativeCharacters(accounts, options, () => metrics, () => interrupted);
    report.setup.nativePreparationSeconds = +((performance.now() - characterPreparationAt) / 1000).toFixed(3);
    if (metrics.serverErrors || metrics.parseErrors || metrics.dropped || metrics.snapshotApplyErrors) throw new Error('Native character preparation had transport/protocol errors.');
    report.setup.storedPopulation = assertStoredPopulation(await readPopulation(lab), options.storedAccounts);
    await writeCache(true);
    report.setup.preparedAt = new Date().toISOString();
    if (options.prepareOnly) { report.setupOnly = true; report.status = 'prepared'; return report; }
    let expected = performance.now() + 50;
    driverTimer = setInterval(() => { const now = performance.now(); metrics.eventLoopLag.add(Math.max(0, now - expected)); expected = now + 50; for (const player of players) player.step(now); }, 50);
    for (const target of options.stages) {
      if (interrupted) throw new Error('Interrupted');
      const populationBeforeStage = assertStoredPopulation(await readPopulation(lab), options.storedAccounts);
      metrics = freshMetrics(); const rampAt = performance.now(); const admissionErrors = [];
      while (players.length < target) {
        if (interrupted) throw new Error('Interrupted during ramp');
        const at = performance.now(); const player = new Player(accounts[players.length], players.length, options, () => metrics); players.push(player);
        try { await player.connect(); } catch (error) { admissionErrors.push(error.message); player.close(); break; }
        await sleep(Math.max(0, 1000 / options.connectRate - (performance.now() - at)));
      }
      const ramp = { seconds: +((performance.now() - rampAt) / 1000).toFixed(2), admissionErrors };
      if (options.warmup) await sleep(options.warmup * 1000);
      ramp.warmupSeconds = options.warmup;
      await sample();
      // Capture through the asynchronous resource boundary, immediately before
      // resetting metrics: recovery must never erase admission/warmup errors.
      for (const key of ['serverErrors', 'dropped', 'parseErrors', 'snapshotApplyErrors', 'snapshotWaitingForResync', 'resyncRequests', 'resyncRecovered', 'staleSnapshots', 'repeatedFullSnapshots', 'seqGaps', 'errorExamples', 'droppedExamples', 'snapshotErrorExamples', 'deaths', 'revivesSent', 'mapTransfers', 'mapTransferExamples', 'stateReasons', 'mapResidenceClientMs']) ramp[key] = metrics[key];
      report.setup.nativeReturns = players.filter(p => p.nativeReturn).map(p => ({ client:p.index, ...p.nativeReturn }));
      const invalidPlayers = nativeStagePrecondition(players, options);
      if (players.length !== target || invalidPlayers.length || admissionErrors.length) {
        report.setup.preMeasurementFailure = { target, at:new Date().toISOString(), invalidPlayers, admissionErrors, ramp };
        throw new Error('Native map/channel/alive precondition failed before measurement; no known-invalid timed stage was run');
      }
      const measurementStartedEpochMs = Date.now(), begin = performance.now(), cpuBefore = process.cpuUsage(), resourceStartIndex = Math.max(0, resources.length - 1);
      const base = players.map(p => p.snapshots); metrics = freshMetrics();
      for (const player of players) player.lastStep = begin;
      process.stderr.write(`Measure ${options.scenario}: target=${target}, ready=${players.filter(p => p.ready).length}, ${options.duration}s\n`);
      const measurementDeadline = begin + options.duration * 1000;
      while (!interrupted) {
        const remainingMs = measurementDeadline - performance.now();
        if (remainingMs <= 0) break;
        await sleep(Math.max(1, Math.min(1000, remainingMs)));
      }
      const measurementEndedEpochMs = Date.now(), elapsed = (performance.now() - begin) / 1000, cpu = process.cpuUsage(cpuBefore), now = performance.now();
      const rates = players.map((p, i) => (p.snapshots - base[i]) / elapsed);
      const roomDistribution = {}; for (const player of players) if (player.ready) { const key = `${player.mapId}:${player.khu}`; roomDistribution[key] = (roomDistribution[key] ?? 0) + 1; }
      const expectedRoomDistribution = {};
      for (let i = 0; i < target; i++) { const room = `${options.expectedMap}:${options.scenario === 'distributed' ? i % options.rooms + 1 : 1}`; expectedRoomDistribution[room] = (expectedRoomDistribution[room] ?? 0) + 1; }
      const clientSnapshots = players.map(p => p.snapshotSummary(metrics, now));
      const clientActions = players.map(p => { const { metrics: ignored, ...actions } = p.actionMetrics(metrics); return { client: p.index, ...actions }; });
      const result = { target, totalRegisteredAccounts: accounts.length, storedPopulation: populationBeforeStage, expectedRoomDistribution,
        measurementStartedAt: new Date(measurementStartedEpochMs).toISOString(), measurementEndedAt: new Date(measurementEndedEpochMs).toISOString(), measurementStartedEpochMs, measurementEndedEpochMs,
        clientSnapshots, clientActions, ready: players.filter(p => p.ready).length, requestedDurationSeconds: options.duration, durationSeconds: +elapsed.toFixed(3), measurementInterrupted: interrupted, ramp, ...metrics,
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
      try { result.populationAfterStage = assertStoredPopulation(await readPopulation(lab), options.storedAccounts); }
      catch (error) { result.populationError = error.message; }
      result.resourceErrors = report.resourceErrors.length; result.resourceError = report.resourceError;
      result.verdict = stageVerdict(result, options);
      if (result.populationError) { result.verdict.pass = false; result.verdict.reasons.push('stored_population_changed'); }
      if (admissionErrors.length) { result.verdict.pass = false; result.verdict.reasons.push('admission_failed'); }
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
    if (report.lab && report.setup.storedPopulation) {
      try { report.finalStoredPopulation = assertStoredPopulation(await (dependencies.readPopulation ?? readStoredPopulation)(report.lab), options.storedAccounts); }
      catch (error) { report.populationError = error.message; report.status = 'error'; for (const stage of report.stages) { stage.verdict.pass = false; stage.verdict.reasons.push('stored_population_changed'); } }
    }
    await sample();
    report.resourcesSummary = summarizeResources(resources);
    report.lifetimeOom = Object.entries(report.resourcesSummary?.memoryEventsLifetime ?? {}).some(([key, value]) => ['oom', 'oom_kill', 'oom_group_kill'].includes(key) && value > 0);
    if (options.cgroup && !report.stages.length && (report.resourceErrors.length || report.lifetimeOom)) {
      report.status = 'error'; report.error ??= report.lifetimeOom ? 'Lifetime cgroup OOM during preparation/cleanup' : 'Resource monitoring failed during preparation/cleanup';
    }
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
