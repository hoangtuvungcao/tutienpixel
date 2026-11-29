const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');
const data = require('./sql-seed.cjs')('game_data');
const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');

function functionAt(marker) {
  const start = source.indexOf(marker);
  assert.notEqual(start, -1, marker);
  let end = source.indexOf('{', start), depth = 0;
  for (; end < source.length; end++) {
    if (source[end] === '{') depth++;
    if (source[end] === '}' && --depth === 0) break;
  }
  assert.equal(depth, 0);
  return source.slice(start, end + 1);
}

function fixture() {
  const sent = [], dialogs = [], rings = [], captions = [];
  let refreshed = 0;
  const ns = {
    ITEMS: data.ITEMS,
    Inventory: { add() { throw new Error('online craft cannot create local items'); } },
    Quest: { payRecipe() { throw new Error('online craft cannot spend local inputs'); } },
    HUD: { setCaption(value) { captions.push(value); }, openDialog(...args) { dialogs.push(args); },
      refreshBag() { refreshed++; } },
    VFX: { spawnRing(...args) { rings.push(args); }, spawnSmoke() {}, spawnMote() {} },
    Gateway: { connected: true, ready: true, cmd(command, payload, receive) { sent.push({ command, payload, receive }); } },
  };
  const scene = { player: {}, brewing: null };
  const globals = { n: ns, i: scene, h: () => ns.Gateway.connected && ns.Gateway.ready,
    r() { throw new Error('online craft cannot fire and forget'); }, Math };
  const tick = functionAt('function (a) { var t = i.brewing;');
  vm.runInNewContext(functionAt('function completeOnlineBrew(') + '\nglobalThis.tick = ' + tick + ';', globals);
  return { ns, sent, dialogs, rings, captions, scene,
    get refreshed() { return refreshed; },
    finish(make = 'bao_menh_phu', online = true) {
      scene.brewing = { make, online, t: 4, acc: 0, prop: { x: 528, y: 368 } };
      globals.tick(0.1);
      return sent.at(-1);
    } };
}

test('brewing animation waits for server result before showing reward or success effects', () => {
  const f = fixture();
  const request = f.finish();
  assert.equal(request.command, 'brew');
  assert.deepEqual(JSON.parse(JSON.stringify(request.payload)), { recipeId: 'bao_menh_phu' });
  assert.equal(f.scene.brewing, null);
  assert.equal(f.dialogs.length, 0);
  assert.equal(f.rings.length, 0);
  request.receive({ ok: true, success: true, itemId: 'bao_menh_phu', n: 1 });
  assert.equal(f.dialogs.at(-1)[0], data.ITEMS.bao_menh_phu.name);
  assert.equal(f.dialogs.at(-1)[2].reward[0].qty, 1);
  assert.equal(f.rings.length, 1);
  assert.equal(f.refreshed, 1);
});

test('rejected or pending craft shows no reward and only retries after an explicit click', () => {
  const f = fixture();
  for (const reply of [undefined, { ok: false, retryable: true }, { ok: false, pending: true }]) {
    const request = f.finish();
    request.receive(reply);
    assert.equal(f.rings.length, 0);
    const dialog = f.dialogs.at(-1);
    assert.equal(dialog[2].reward, undefined);
    const count = f.sent.length;
    assert.equal(f.sent.length, count);
    dialog[2].onAction();
    assert.equal(f.sent.length, count + 1);
  }
  f.sent.at(-1).receive({ ok: false, why: 'Thiếu nguyên liệu.' });
  assert.equal(f.dialogs.at(-1)[1], 'Thiếu nguyên liệu.');
  assert.equal(f.dialogs.at(-1)[2].onAction, undefined);
});

test('disconnect during the animation keeps the craft on the authoritative path', () => {
  const f = fixture();
  f.ns.Gateway.connected = false;
  f.ns.Gateway.ready = false;
  const request = f.finish('truc_co_dan', true);
  assert.equal(request.command, 'brew');
  assert.equal(f.rings.length, 0);
});

test('failed server fusion never displays an item reward or a success cutscene', () => {
  const f = fixture();
  const request = f.finish('ghep_yeu_dan');
  request.receive({ ok: true, success: false, n: 0, itemId: 'yeu_dan_cap_3' });
  assert.equal(f.dialogs.at(-1)[0], 'Ghép Yêu Đan');
  assert.match(f.dialogs.at(-1)[1], /tan trong lò/);
  assert.equal(f.dialogs.at(-1)[2], undefined);
  assert.equal(f.rings.length, 0);
});
