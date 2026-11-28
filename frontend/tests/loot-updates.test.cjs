const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
const start = source.indexOf('i.onServerLoot = function (n)');
const end = source.indexOf(', i.onServerLootGone =', start);
assert.ok(start !== -1 && end > start, 'the actual server loot handler must be present');

function fixture() {
  const scene = { drops: [] };
  vm.runInNewContext(source.slice(start, end) + ';', {
    i: scene, Math, Number, Date: { now: () => 5000 },
    ut: id => scene.drops.find(drop => drop.lootId === id) || null,
  });
  return scene;
}

function spawn(scene, extra = {}) {
  scene.onServerLoot([{ id: 'quest-drop', item: 'manh_bi_tich_ha', n: 3,
    owner: 'player-a', age: 4, x: 100, y: 200, ...extra }]);
  return scene.drops[0];
}

test('same-ID partial quest loot updates quantity and allows another pickup attempt', () => {
  const scene = fixture();
  const drop = spawn(scene);
  drop.asked = true;
  scene.onServerLoot([{ id: 'quest-drop', item: 'manh_bi_tich_ha', qty: 2, n: 2, x: 100, y: 200 }]);
  assert.equal(scene.drops.length, 1);
  assert.equal(scene.drops[0], drop, 'the visible drop must keep its local identity');
  assert.equal(drop.n, 2);
  assert.equal(drop.asked, false);
  assert.equal(drop.owner, 'player-a', 'a quantity-only packet must retain ownership');
  assert.equal(drop.age, 4);
  assert.equal(drop.age0, 4);
  assert.equal(drop.nhanLuc, 5000);
});

test('quantity-only updates accept qty and preserve position, item, animation and retry state', () => {
  const scene = fixture();
  const drop = spawn(scene);
  Object.assign(drop, { x: 104, y: 180, state: 'fly', t: 0.3, granted: true,
    flyTo: 'player-b', xinLaiLuc: 6500, asked: true });
  scene.onServerLoot([{ id: 'quest-drop', qty: 1, x: 900, y: 800, item: 'other-item' }]);
  assert.equal(drop.n, 1);
  assert.equal(drop.asked, false);
  assert.equal(drop.itemId, 'manh_bi_tich_ha');
  assert.equal(drop.x, 104);
  assert.equal(drop.y, 180);
  assert.equal(drop.state, 'fly');
  assert.equal(drop.t, 0.3);
  assert.equal(drop.granted, true);
  assert.equal(drop.flyTo, 'player-b');
  assert.equal(drop.xinLaiLuc, 6500);
});

test('explicit authoritative ownership and age update without restarting the drop animation', () => {
  const scene = fixture();
  const drop = spawn(scene, { age: 0 });
  assert.equal(drop.state, 'fall');
  scene.onServerLoot([{ id: 'quest-drop', owner: null, age: 8 }]);
  assert.equal(drop.owner, null);
  assert.equal(drop.age, 8);
  assert.equal(drop.age0, 8);
  assert.equal(drop.nhanLuc, 5000);
  assert.equal(drop.n, 3, 'omitted quantity must preserve the last authoritative count');
  assert.equal(drop.state, 'fall');
});
