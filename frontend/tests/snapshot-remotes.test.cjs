const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');

function fixture(selfId = 'self', { realEnemies = false, realBuffer = false, realRemote = false } = {}) {
  let clock = 1000;
  const created = [], buffered = [], sent = [], enemyPackets = [];
  const local = { x: 10, y: 20, hp: 100, hpMax: 100, bp: 50, bpMax: 50, path: [1], downed: false };
  const namespace = { SceneWorld: { player: local, enemies: [] }, Game: { time: 0 },
    ENEMY_DEFS: { ordinary: {} }, Enemy: {
      create(fields) { return { ...fields, def: thisNamespace.ENEMY_DEFS[fields.type], hp: 100 }; },
      flinch() {},
      datBienDi(enemy, on) { enemy.bienDi = on; },
    }, Player: {
    knockDown(player) { player.downed = true; },
    revive(player, health) { player.downed = false; player.hp = health * player.hpMax; },
  }, VFX: { spawnRing() {}, spawnText() {} }, RemotePlayer: {
    create(id, identity) { created.push(id); return { id, identity }; },
    setIdentity(remote, identity) { remote.identity = identity; },
    setTarget(remote, fields) { Object.assign(remote, fields); },
  } };
  const thisNamespace = namespace;
  const spriteRequests = [], readySheets = new Map();
  if (realRemote) {
    Object.assign(namespace, {
      CONFIG: { CHAR_ANCHOR_Y: 40, FLY: { RISE_TIME: 1, HOVER: 12, TRAIL_EVERY: 0.1 },
        PLAYER: { CAST_MOVE_MULT: 1 }, DOWNED: { BLOOD_EVERY: 1 }, MEDITATE: { MOTE_EVERY: 0.2 } },
      SpriteFactory: {
        request(cfg) { spriteRequests.push(cfg); return { key: cfg.outfit, sheet: null, pending: true }; },
        peek(key) { return readySheets.get(key) || null; },
      },
    });
    const remoteStart = source.indexOf('// Module #451:');
    const remoteBlock = source.slice(remoteStart, source.indexOf('\n} catch (err)', remoteStart));
    vm.runInNewContext(remoteBlock.slice(remoteBlock.indexOf('!function')), { __ns_: namespace });
  }
  const snapStart = source.indexOf('// Module #455:');
  const snapBlock = source.slice(snapStart, source.indexOf('\n} catch (err)', snapStart));
  vm.runInNewContext(snapBlock.slice(snapBlock.indexOf('!function')), { __ns_: namespace });
  const gateway = { selfId, remotes: {}, roster: {}, mapEpoch: 1 };
  const targets = {}, samples = {};
  const globals = { e: namespace, n: gateway, T: namespace.SnapDelta.create(), P: true, M: 1,
    c() {}, o: [], a: 160, S: null, V() {}, _e: 0, m: samples, ne: targets, L: [], W: 0, O: 0, p: 0, H: 0,
    v: { lastSnapAt: 0, snaps: 0, gapSum: 0, gapMin: 1e9, gapMax: 0, snap2Full: 0, snap2Stale: 0, resyncs: 0, aoiExits: 0 },
    y(id, at, x, y) { buffered.push({ id, at, x, y }); },
    we(fields) { enemyPackets.push(fields); }, Ce: id => gateway.roster[id] || null, Xe: () => null,
    Ue(id) { delete gateway.remotes[id]; delete targets[id]; delete samples[id]; },
    hn: (scene, id) => scene.enemies.find(enemy => enemy.id === id) || null,
    x: { on: false, KIND: {}, FIX: {}, count() {}, sample() {} }, fe(packet) { sent.push(packet); },
    Fe(player, x, y) { player.x = x; player.y = y; }, De() {}, Ve: () => false,
  };
  const applyStart = source.indexOf('    function Ie(t)');
  const applyEnd = source.indexOf('\n    var _e =', applyStart);
  const selfStart = source.indexOf('    function Ne(e)');
  const selfEnd = source.indexOf('\n    function Oe', selfStart);
  const identityStart = source.indexOf('    function Ae(', applyEnd);
  const identityEnd = source.indexOf('\n    function Ue(', identityStart);
  const routeStart = source.indexOf('        case "snap":');
  const routeEnd = source.indexOf('        case "formation":', routeStart);
  assert.ok(applyStart >= 0 && applyEnd > applyStart && selfStart >= 0 && selfEnd > selfStart);
  assert.ok(routeStart >= 0 && routeEnd > routeStart);
  assert.ok(identityStart >= 0 && identityEnd > identityStart);
  vm.runInNewContext(source.slice(selfStart, selfEnd) + '\n' + source.slice(identityStart, identityEnd) + '\n' + source.slice(applyStart, applyEnd) +
    '\nfunction receive(t) { switch (t.op) {\n' + source.slice(routeStart, routeEnd) + '\n} }', globals);
  if (realBuffer) {
    const bufferStart = source.indexOf('    var d = null;', source.indexOf('// Module #457:'));
    const bufferEnd = source.indexOf('\n    var v =', bufferStart);
    assert.ok(bufferStart >= 0 && bufferEnd > bufferStart);
    Object.assign(globals, { t: 160, i: 0, r: null, u: 0, Date: { now: () => clock } });
    globals.v.underruns = 0;
    vm.runInNewContext(source.slice(bufferStart, bufferEnd), globals);
  }
  if (realEnemies) {
    const helpersStart = source.indexOf('    P.linhThuCloneDefinition =');
    const helpersEnd = source.indexOf('\n    var D =', helpersStart);
    const drawStart = source.indexOf('P.draw = function (e, n, t, r, h)');
    const drawEnd = source.indexOf('\n    var K =', drawStart);
    assert.ok(helpersStart >= 0 && helpersEnd > helpersStart && drawStart >= 0 && drawEnd > drawStart);
    vm.runInNewContext(source.slice(helpersStart, helpersEnd) + '\n' + source.slice(drawStart, drawEnd),
      { P: namespace.Enemy, a: namespace });
    const enemyStart = source.indexOf('    function we(n, t)');
    const enemyEnd = source.indexOf('\n    function Fe(', enemyStart);
    assert.ok(enemyStart >= 0 && enemyEnd > enemyStart);
    vm.runInNewContext(source.slice(enemyStart, enemyEnd).replace('function we(', 'function applyEnemySnapshots('), globals);
    globals.we = (fields, at) => { enemyPackets.push(fields); globals.applyEnemySnapshots(fields, at); };
  }
  return { gateway, local, namespace, cache: globals.T, stats: globals.v, created, buffered, sent, enemyPackets, targets, samples, spriteRequests, readySheets,
    at(value) { clock = value; },
    receive: fields => globals.receive({ t: 10000, ep: 1, ...fields }) };
}

test('authoritative snapshot disguises refresh the real remote identity and discard obsolete pending sheets', () => {
  const f = fixture('self', { realRemote: true });
  const original = { name: 'Original', cfg: { outfit: 'original' }, realm: 'realm', tong: 'sect', dh: 'title' };
  f.gateway.roster.other = original;
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [{ id: 'other', x: 30, y: 40,
    name: original.name, cfg: original.cfg }], ef: [] });
  const remote = f.gateway.remotes.other;
  f.namespace.RemotePlayer.draw(remote, {}, 0, 0);
  assert.equal(remote.sheetKey, 'original');
  assert.equal(remote.sheetPending, true);
  assert.equal(f.spriteRequests.length, 1);

  let identityUpdates = 0;
  const setIdentity = f.namespace.RemotePlayer.setIdentity;
  f.namespace.RemotePlayer.setIdentity = (...args) => { identityUpdates++; return setIdentity(...args); };
  f.receive({ op: 'snap2', full: false, sq: 2, p: [{ id: 'other', name: 'Disguised', cfg: { outfit: 'borrowed' } }] });
  assert.equal(f.gateway.remotes.other, remote, 'identity changes preserve the remote and its movement buffer');
  assert.equal(remote.name, 'Disguised');
  assert.equal(remote.cfg.outfit, 'borrowed');
  assert.equal(f.gateway.roster.other.name, 'Disguised');
  assert.deepEqual([remote.realm, remote.tong, remote.dh], ['realm', 'sect', 'title']);
  assert.equal(remote.sheet, null);
  assert.equal(remote.sheetKey, null);
  f.readySheets.set('original', { obsolete: true });
  f.namespace.RemotePlayer.update(remote, 0.05);
  assert.equal(remote.sheet, null, 'completion of the old request cannot restore an obsolete appearance');
  f.namespace.RemotePlayer.draw(remote, {}, 0, 0);
  assert.equal(remote.sheetKey, 'borrowed');
  assert.equal(f.spriteRequests.length, 2);
  assert.equal(identityUpdates, 1);

  f.receive({ op: 'snap2', full: false, sq: 3, p: [{ id: 'other', x: 31 }] });
  f.receive({ op: 'snap2', full: true, sq: 4, pf: [{ id: 'other', x: 31, y: 40,
    name: 'Disguised', cfg: { outfit: 'borrowed' } }], ef: [] });
  assert.equal(identityUpdates, 1, 'position-only and equivalent full identities must be no-ops');
  assert.equal(remote.sheetKey, 'borrowed');

  f.receive({ op: 'snap2', full: false, sq: 5, p: [{ id: 'other', name: original.name, cfg: original.cfg }] });
  assert.equal(remote.name, original.name);
  assert.equal(remote.cfg.outfit, 'original');
  assert.equal(identityUpdates, 2);
  assert.equal(remote.sheetKey, null);
  f.readySheets.set('borrowed', { obsolete: true });
  f.namespace.RemotePlayer.update(remote, 0.05);
  assert.equal(remote.sheet, null, 'the expired disguise request cannot win after restoration');
  assert.equal(f.gateway.remotes.self, undefined);
  assert.equal(f.sent.length, 0);
});

test('legacy snapshots never materialize or interpolate the local player as a remote', () => {
  for (const selfId of ['self', 7]) {
    const f = fixture(selfId);
    const self = { id: String(selfId), x: 70, y: 80, st: 'sit', fly: 1, dn: 1 };
    f.receive({ op: 'snap', p: [self], e: [] });
    assert.equal(Object.keys(f.gateway.remotes).length, 0);
    assert.equal(f.created.length, 0);
    assert.equal(f.buffered.length, 0);
    f.receive({ op: 'snap', p: [self, { id: 'other', x: 90, y: 100 }], e: [] });
    assert.deepEqual(Object.keys(f.gateway.remotes), ['other']);
    assert.deepEqual(f.created, ['other']);
    assert.deepEqual(f.buffered.map((sample) => sample.id), ['other']);
    assert.equal(f.gateway.remotes.other.x, 90);
    assert.deepEqual([f.local.x, f.local.y, f.local.downed], [10, 20, false]);
    assert.equal(f.enemyPackets.length, 2, 'self-only snapshots must still apply enemy state');
  }
});

test('snap2 keeps self in its delta cache while applying only other players visually', () => {
  const f = fixture();
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [
    { id: 'self', x: 70, y: 80 }, { id: 'other', x: 90, y: 100 },
  ], ef: [] });
  assert.equal(f.cache.players.size, 2);
  assert.equal(f.cache.players.get('self').x, 70);
  assert.deepEqual(Object.keys(f.gateway.remotes), ['other']);
  f.receive({ op: 'snap2', full: false, sq: 2, p: [{ id: 'self', x: 77 }, { id: 'other', x: 99 }] });
  assert.equal(f.cache.sq, 2);
  assert.equal(f.cache.players.get('self').x, 77);
  assert.equal(f.gateway.remotes.other.x, 99);
  assert.deepEqual(f.created, ['other']);
  assert.ok(f.buffered.every((sample) => sample.id === 'other'));
  assert.equal(f.stats.resyncs, 0);
  assert.equal(f.sent.length, 0, 'a valid self delta must never trigger a resync');
});

test('stale map snapshots and AOI exits retain existing protocol behavior', () => {
  const f = fixture();
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [{ id: 'self', x: 1, y: 2 }, { id: 'other', x: 3, y: 4 }], ef: [] });
  f.receive({ op: 'snap2', full: true, sq: 5, ep: 99, pf: [{ id: 'stale', x: 1, y: 2 }], ef: [] });
  assert.equal(f.cache.sq, 1);
  assert.equal(f.stats.snap2Stale, 1);
  assert.deepEqual(Object.keys(f.gateway.remotes), ['other']);
  f.receive({ op: 'snap2', full: false, sq: 2, gp: ['other'], p: [{ id: 'self', x: 5 }] });
  assert.equal(f.cache.players.size, 1);
  assert.equal(f.cache.players.has('self'), true);
  assert.equal(Object.keys(f.gateway.remotes).length, 0);
  assert.equal(f.stats.aoiExits, 1);
});

test('local health, down/revive and status routes remain independent of visual self suppression', () => {
  const f = fixture();
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [{ id: 'self', x: 70, y: 80 }], ef: [] });
  f.receive({ op: 'you', hp: 60, mp: 30, sp: 20, bp: 10, dn: 1 });
  assert.deepEqual([f.local.hp, f.local.mp, f.local.sp, f.local.bp, f.local.downed], [60, 30, 20, 10, true]);
  f.receive({ op: 'status', ht: 2, hm: 1.2, rt: 1 });
  assert.equal(f.local.hasteT, 2);
  assert.equal(f.local.hasteMult, 1.2);
  assert.equal(f.local.rootT, 1);
  assert.equal(f.local.path.length, 0);
  f.receive({ op: 'you', hp: 90, dn: 0 });
  assert.equal(f.local.downed, false);
  assert.equal(f.local.hp, 90);
  assert.deepEqual([f.local.x, f.local.y], [10, 20]);
  assert.equal(Object.keys(f.gateway.remotes).length, 0);
});

test('a full resync after a missed removal removes server ghosts and preserves local story entities', () => {
  const f = fixture();
  const ordinary = { id: 'mob', def: {}, dead: false, netSeen: true, xa: false };
  const special = { id: 'special', def: { tamLo: true }, dead: false, netSeen: true, xa: false };
  const story = { id: 'story', def: {}, dead: false, netSeen: true, xa: false };
  f.namespace.SceneWorld.enemies.push(ordinary, special, story);
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [
    { id: 'self', x: 10, y: 20 }, { id: 'gone', x: 90, y: 100 }, { id: 'kept', x: 40, y: 50 },
  ], ef: [{ id: 'mob', x: 1, y: 2 }, { id: 'special', x: 3, y: 4 }] });
  for (const id of ['mob', 'special', 'story']) { f.targets[id] = { x: 1, y: 2 }; f.samples[id] = [1]; }
  const storyBefore = { ...story };
  // Removal was sequence 2, but the client only sees a later delta and must
  // request a full state without applying or visually pruning the bad base.
  f.receive({ op: 'snap2', full: false, sq: 3, p: [{ id: 'kept', x: 44 }] });
  assert.equal(f.stats.resyncs, 1);
  assert.ok(f.gateway.remotes.gone);
  assert.equal(ordinary.xa, false);
  f.receive({ op: 'snap2', full: true, sq: 4, pf: [
    { id: 'self', x: 10, y: 20 }, { id: 'kept', x: 44, y: 50 },
  ], ef: [] });
  assert.deepEqual(Object.keys(f.gateway.remotes), ['kept']);
  assert.equal(f.cache.players.has('self'), true);
  assert.equal(f.cache.mobs.size, 0);
  for (const enemy of [ordinary, special]) {
    assert.equal(enemy.netSeen, false);
    assert.equal(enemy.xa, true, 'all removed server mobs must be hidden, including ordinary ones');
    assert.equal(f.targets[enemy.id], undefined);
    assert.equal(f.samples[enemy.id], undefined);
  }
  assert.deepEqual(story, storyBefore);
  assert.ok(f.targets.story && f.samples.story, 'non-codec local state must not be pruned');
  assert.deepEqual([f.local.x, f.local.y, f.local.hp], [10, 20, 100]);
  assert.equal(f.stats.aoiExits, 1);
});

test('full removal inference is deduplicated, epoch guarded, and only applies after a valid codec update', () => {
  const f = fixture();
  const mob = { id: 'mob', def: {}, dead: false, netSeen: true, xa: false };
  f.namespace.SceneWorld.enemies.push(mob);
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [{ id: 'other', x: 1, y: 2 }], ef: [{ id: 'mob', x: 3, y: 4 }] });
  f.receive({ op: 'snap2', full: true, sq: 2, ep: 99, pf: [], ef: [] });
  assert.ok(f.gateway.remotes.other);
  assert.equal(mob.netSeen, true);
  assert.equal(mob.xa, false);
  f.receive({ op: 'snap2', full: true, sq: 2, p: [{ id: 'unknown', x: 5 }], ef: [] });
  assert.ok(f.gateway.remotes.other, 'an invalid full state cannot clear live visuals');
  assert.equal(f.cache.sq, 1);
  assert.equal(mob.xa, false);
  f.receive({ op: 'snap2', full: true, sq: 3, pf: [], ef: [], gp: ['other', 'other'], ge: ['mob', 'mob'] });
  assert.equal(Object.keys(f.gateway.remotes).length, 0);
  assert.equal(f.stats.aoiExits, 1, 'explicit and inferred player removals are applied once');
  assert.equal(mob.netSeen, false);
  assert.equal(mob.xa, true);
});

test('a removed server mob reappears through the real snapshot path without stale interpolation', () => {
  const f = fixture('self', { realEnemies: true });
  const self = { id: 'self', x: 10, y: 20 };
  const first = { id: 'mob', t: 'ordinary', x: 30, y: 40, dir: 0, st: 'idle', hp: 50, hm: 100, d: 0 };
  const story = { id: 'story', def: {}, dead: false, xa: false };
  f.namespace.SceneWorld.enemies.push(story);
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [self], ef: [first] });
  const mob = f.namespace.SceneWorld.enemies.find(enemy => enemy.id === 'mob');
  f.samples.mob = [1];
  assert.equal(mob.netSeen, true);
  f.receive({ op: 'snap2', full: true, sq: 2, pf: [self], ef: [] });
  assert.equal(mob.xa, true);
  assert.equal(mob.dead, false, 'AOI removal must not trigger combat death');
  assert.equal(f.targets.mob, undefined);
  assert.equal(f.samples.mob, undefined);
  f.receive({ op: 'snap2', full: true, sq: 3, pf: [self], ef: [{ ...first, x: 120, y: 140 }] });
  assert.equal(f.namespace.SceneWorld.enemies.find(enemy => enemy.id === 'mob'), mob);
  assert.equal(mob.xa, false);
  assert.equal(mob.netSeen, true);
  assert.deepEqual([mob.x, mob.y, f.targets.mob.x, f.targets.mob.y], [120, 140, 120, 140]);
  assert.equal(f.namespace.SceneWorld.enemies[0], story);
  assert.deepEqual(story, { id: 'story', def: {}, dead: false, xa: false });
  f.receive({ op: 'snap2', full: true, sq: 4, pf: [self], ef: [{ ...first, x: 120, y: 140 }] });
  assert.equal(mob.xa, false, 'an unchanged full snapshot cannot hide a retained entity');
  assert.equal(f.stats.aoiExits, 0);
});

test('server mutation snapshots toggle real variants and never confuse burn DPS with mutation', () => {
  const f = fixture('self', { realEnemies: true });
  const mob = { id: 'mob', t: 'ordinary', x: 30, y: 40, dir: 0, st: 'idle', hp: 2000, hm: 2000, d: 0, mu: true, bd: 0 };
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [], ef: [mob] });
  const enemy = f.namespace.SceneWorld.enemies.find(e => e.id === 'mob');
  assert.equal(enemy.bienDi, true);
  assert.equal(enemy.hpMax, 2000);
  f.receive({ op: 'snap2', full: false, sq: 2, e: [{ id: 'mob', mu: false, hp: 100, hm: 100, bn: 5, bd: 25 }] });
  assert.equal(enemy.bienDi, false, 'a fresh ordinary respawn restores the original visual variant');
  assert.equal(enemy.hpMax, 100);
  assert.equal(enemy.burnT, 5);
  f.receive({ op: 'snap', p: [], e: [{ ...mob, mu: false, bn: 5, bd: 25 }] });
  assert.equal(enemy.bienDi, false, 'nonzero burn damage must not activate mutant art or stats');
});

test('native Linh Thu snapshots create targetable clone enemies with lazy real-account visuals', () => {
  const f = fixture('self', { realEnemies: true, realRemote: true });
  const clone = { id: 'ltc:owner', t: 'lt_phan_than', nativeLinhThu: true, pt: true, owner: 'owner',
    name: 'Đồng môn', appearance: { outfit: 'guild-owner', weapon: 'sword' }, side: 1,
    x: 300, y: 420, dir: 2, st: 'idle', hp: 60, hm: 120, d: false };
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [], ef: [clone,
    { ...clone, id: 'unknown', t: 'unrecognized' },
    { ...clone, id: 'not-native', nativeLinhThu: false },
    { ...clone, id: 'bad-appearance', appearance: [] }] });
  const enemy = f.namespace.SceneWorld.enemies[0];
  assert.equal(f.namespace.SceneWorld.enemies.length, 1);
  assert.equal(enemy.type, 'lt_phan_than');
  assert.deepEqual([enemy.id, enemy.owner, enemy.side, enemy.hp, enemy.hpMax], ['ltc:owner', 'owner', 1, 60, 120]);
  assert.equal(enemy.cloneVisual, undefined, 'offscreen admission never requests a player sheet');
  assert.equal(f.spriteRequests.length, 0);
  f.namespace.Enemy.draw(enemy, {}, 10, 20, 1);
  const visual = enemy.cloneVisual;
  assert.equal(visual.phanThan, true);
  assert.deepEqual([visual.name, visual.cfg.outfit, visual.hp, visual.x, visual.y, visual.dir], ['Đồng môn', 'guild-owner', .5, 300, 420, 2]);
  assert.equal(visual.sheetKey, 'guild-owner');
  assert.equal(f.spriteRequests.length, 1);
  assert.equal(Object.keys(f.gateway.remotes).length, 0);
  assert.equal(Object.keys(f.gateway.roster).length, 0, 'visual clone proxies never become online players');

  f.receive({ op: 'snap2', full: false, sq: 2, e: [{ id: clone.id, name: 'Đổi tên', appearance: { outfit: 'new-owner' }, x: 350, hp: 30 }] });
  assert.equal(f.namespace.SceneWorld.enemies[0], enemy);
  assert.equal(enemy.cloneVisual, visual);
  assert.equal(visual.sheetKey, null, 'a changed account appearance invalidates the previous sheet');
  enemy.x = 325; // Actual interpolated Enemy position, distinct from the latest network target.
  f.namespace.Enemy.draw(enemy, {}, 10, 20, 1.1);
  assert.deepEqual([visual.name, visual.cfg.outfit, visual.hp, visual.x, visual.y], ['Đổi tên', 'new-owner', .25, 325, 420]);
  assert.equal(f.spriteRequests.length, 2);
  f.namespace.LinhThuUI = { tran: { doi: 0 } };
  assert.equal(f.namespace.RemotePlayer.tagStyle(visual).doiThu, true);
  f.namespace.LinhThuUI.tran.doi = 1;
  assert.equal(f.namespace.RemotePlayer.tagStyle(visual).doiThu, false);
});

test('clone death and AOI removal suppress drawing and reentry preserves the same enemy', () => {
  const f = fixture('self', { realEnemies: true, realRemote: true });
  const clone = { id: 'ltc:owner', t: 'lt_phan_than', nativeLinhThu: true, pt: true, owner: 'owner',
    name: 'Đồng môn', appearance: { outfit: 'guild-owner' }, side: 0, x: 20, y: 30, dir: 1, st: 'idle', hp: 100, hm: 100, d: false };
  f.receive({ op: 'snap2', full: true, sq: 1, pf: [], ef: [clone] });
  const enemy = f.namespace.SceneWorld.enemies[0];
  let draws = 0;
  f.namespace.RemotePlayer.draw = () => { draws++; };
  f.namespace.Enemy.draw(enemy, {}, 0, 0, 1);
  assert.equal(draws, 1);
  f.receive({ op: 'snap2', full: false, sq: 2, e: [{ id: clone.id, d: true, hp: 0 }] });
  f.namespace.Enemy.draw(enemy, {}, 0, 0, 2);
  assert.equal(draws, 1);
  f.receive({ op: 'snap2', full: true, sq: 3, pf: [], ef: [] });
  assert.equal(enemy.netSeen, false);
  f.namespace.Enemy.draw(enemy, {}, 0, 0, 3);
  assert.equal(draws, 1);
  f.receive({ op: 'snap2', full: true, sq: 4, pf: [], ef: [{ ...clone, x: 80, y: 90 }] });
  f.namespace.Enemy.draw(enemy, {}, 0, 0, 4);
  assert.equal(draws, 2);
  assert.equal(f.namespace.SceneWorld.enemies.length, 1);
  assert.equal(f.namespace.SceneWorld.enemies[0], enemy);
  assert.deepEqual([enemy.cloneVisual.x, enemy.cloneVisual.y], [80, 90]);
  f.receive({ op: 'snap2', full: true, sq: 5, pf: [], ef: [] });
  assert.equal(enemy.xa, true, 'a living clone leaving visibility is hidden without simulating death');
  f.namespace.Enemy.draw(enemy, {}, 0, 0, 5);
  assert.equal(draws, 2);
  assert.equal(Object.keys(f.gateway.remotes).length, 0);
});

test('a stationary settling snapshot stops extrapolation before quiet idle', () => {
  const f = fixture('self', { realBuffer: true });
  f.at(1000);
  f.receive({ op: 'snap2', full: true, sq: 1, t: 1000,
    pf: [{ id: 'other', x: 0, y: 4, st: 'walk' }], ef: [] });
  f.at(1100);
  f.receive({ op: 'snap2', full: false, sq: 2, t: 1100,
    p: [{ id: 'other', x: 11, st: 'idle' }] });
  f.at(1200);
  // The server's one settling sample has no entity payload. The real codec
  // still forwards the cached position with the new server timestamp.
  f.receive({ op: 'snap2', full: false, sq: 3, t: 1200 });
  const remote = f.gateway.remotes.other;
  for (const now of [1360, 1500, 2000, 2761]) {
    f.at(now);
    assert.equal(f.gateway.netBuffer.place(remote, 'other'), true);
    assert.equal(remote.x, 11, `idle remote drifted after the settling sample at ${now}`);
    assert.equal(remote.y, 4);
  }
  assert.equal(f.stats.resyncs, 0);
  assert.equal(f.cache.sq, 3, 'remaining idle ticks need no extra network packets');
});
