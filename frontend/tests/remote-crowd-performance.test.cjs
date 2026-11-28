const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function fixture() {
  const requests = [], particles = [], poses = [];
  const namespace = {
    CONFIG: { CHAR_ANCHOR_Y: 40, FLY: { RISE_TIME: 1, HOVER: 12, TRAIL_EVERY: 0.1 },
      PLAYER: { CAST_MOVE_MULT: 1 }, DOWNED: { BLOOD_EVERY: 1 }, MEDITATE: { MOTE_EVERY: 0.2 } },
    Game: { time: 100 }, Renderer: { w: 640, h: 360 },
    Camera: { renderX: () => 0, renderY: () => 0 },
    SceneWorld: { CULL: { remote: 336 } },
    Gateway: { partyMember: () => false },
    Quality: { anNguoi: () => false, chamNguoi: () => false },
    SpriteFactory: {
      request(cfg) { requests.push(cfg); return { key: cfg.outfit, sheet: null, pending: true }; },
      peek() { return null; },
    },
    Player: { phiKiemPose(remote) { poses.push(remote.id); } },
    Pixel: { ellipse() {}, text() {}, MAP_FONT: 'sans-serif' }, Palette: { WORLD: {} }, Sect: {},
    VFX: {
      spawnGather(...args) { particles.push(['gather', ...args]); },
      spawnBloodSpit(...args) { particles.push(['blood', ...args]); },
      spawnFlyTrail(...args) { particles.push(['trail', ...args]); },
    },
  };
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');
  const start = source.indexOf('// Module #451:');
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  vm.runInNewContext(block.slice(block.indexOf('!function')), { __ns_: namespace });
  return { namespace, remote: namespace.RemotePlayer, requests, particles, poses,
    create(id, x = 100, y = 100) {
      const remote = namespace.RemotePlayer.create(id, { name: `player-${id}`, cfg: { outfit: `outfit-${id}` } });
      namespace.RemotePlayer.setTarget(remote, { x, y, hp: 100, state: 'sit' });
      return remote;
    } };
}

test('a thousand offscreen identities do not generate sprite sheets or ambient particles', () => {
  const f = fixture();
  for (let id = 0; id < 1000; id++) {
    const remote = f.create(id, 2000 + id, 2000);
    f.remote.update(remote, 0.05);
    f.remote.offscreen(remote);
    assert.equal(remote.seen, true);
    assert.equal(remote.choSheet, true);
  }
  assert.equal(f.requests.length, 0);
  assert.equal(f.particles.length, 0);
});

test('the first visible draw requests the latest appearance once and keeps pending work asynchronous', () => {
  const f = fixture(), remote = f.create('visible');
  assert.equal(f.requests.length, 0);
  f.remote.draw(remote, {}, 0, 0);
  assert.equal(f.requests.length, 1);
  assert.equal(remote.sheetKey, 'outfit-visible');
  assert.equal(remote.sheetPending, true);
  f.remote.draw(remote, {}, 0, 0);
  f.remote.update(remote, 0.05);
  assert.equal(f.requests.length, 1);
  f.remote.setIdentity(remote, { cfg: { outfit: 'changed' } });
  assert.equal(remote.sheetKey, null);
  assert.equal(remote.sheet, null);
  f.remote.offscreen(remote);
  assert.equal(f.requests.length, 1);
  f.remote.draw(remote, {}, 0, 0);
  assert.equal(f.requests.length, 2);
  assert.equal(remote.sheetKey, 'changed');
});

test('dot-only and hidden remotes keep their visual policy without generating full sheets', () => {
  const f = fixture(), remote = f.create('simple');
  remote.veCham = true;
  f.remote.draw(remote, {}, 0, 0);
  assert.equal(f.requests.length, 0);
  f.namespace.Quality.anNguoi = () => true;
  f.remote.update(remote, 0.05);
  assert.equal(f.particles.length, 0);
  remote.sheet = {};
  f.remote.offscreen(remote);
  assert.deepEqual(f.poses, ['simple'], 'existing flying-weapon pose maintenance remains active');
});

test('offscreen culling preserves interpolation, action time, damage and flight state', () => {
  const f = fixture(), remote = f.create('moving', 2000, 2000);
  f.remote.setTarget(remote, { x: 2200, y: 2000, hp: 50, fly: 1, state: 'walk' });
  remote.hurtT = 0.3;
  f.remote.update(remote, 0.05);
  assert.equal(remote.x, 2120);
  assert.equal(remote.y, 2000);
  assert.equal(remote.hp, 0.5);
  assert.equal(remote.flyRise, 0.05);
  assert.equal(remote.actTime, 0.05);
  assert.equal(remote.hurtT, 0.25);
  assert.equal(f.particles.length, 0);
  f.namespace.Camera.renderX = () => 2000;
  f.namespace.Camera.renderY = () => 1900;
  f.remote.update(remote, 0.05);
  assert.equal(f.particles.length, 1, 'visible flight trails resume without replaying an offscreen backlog');
});

test('nearby particles and existing conservative cull margin stay visible', () => {
  const f = fixture();
  f.remote.update(f.create('near'), 0.05);
  f.remote.update(f.create('edge', 900, 100), 0.05);
  assert.equal(f.particles.length, 2);
  f.remote.update(f.create('far', 1000, 100), 0.05);
  assert.equal(f.particles.length, 2);
});
