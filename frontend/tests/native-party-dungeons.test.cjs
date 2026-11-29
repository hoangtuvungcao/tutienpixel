const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function moduleSource(file, number) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8');
  const start = source.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1);
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  return block.slice(block.indexOf('!function'));
}

function fixture(activity) {
  const sent = [], dialogs = [], now = Date.now();
  const ns = {
    CONFIG: { PROGRESS_KEY: 'progress' },
    Utils: { store: { get: () => ({ svActivity: activity }) } },
    Quest: { flags: { yenLangDay: new Date(now + 25200000).toISOString().slice(0, 10), yenLangCount: 3 } },
    SceneWorld: { player: { realmId: 'luyen_khi_7' }, map: { data: { id: 'mieu_hoang' } } },
    Gateway: { connected: true, ready: true, party: null, partyEnterDungeon: map => sent.push(map) },
    HUD: { openDialog: (title, text, options) => dialogs.push({ title, text, options }) },
  };
  const context = vm.createContext({ __ns_: ns, Date, Math, window: {}, document: { body: null }, setTimeout: () => 1, setInterval: () => 1 });
  vm.runInContext(moduleSource('03_cultivation_and_game_systems.js', 75), context);
  vm.runInContext(moduleSource('09_hud_and_modal_controllers.js', 536), context);
  return { ns, sent, dialogs };
}

test('Yen Lang own live receipt exposes free reentry after logout even at daily limit', () => {
  const f = fixture({ id: 'yl-owned-run', kind: 'yenlang', active: true, end: Date.now() + 60000 });
  const choice = f.ns.YenLangUI.choice();
  assert.equal(choice.disabled, false);
  assert.equal(choice.label, 'Vào lại Yên Lãng Sơn');
  assert.equal(choice.phu, null);
  choice.onChoose();
  assert.equal(f.dialogs.at(-1).options.actionLabel, 'Vào lại');
  assert.match(f.dialogs.at(-1).text, /không tính thêm lượt/);
  f.dialogs.at(-1).options.onAction();
  assert.deepEqual(f.sent, ['yen_lang_son']);
});

test('Yen Lang expired, inactive and unrelated receipts cannot bypass daily admission UI', () => {
  for (const activity of [null, { kind: 'yenlang', active: true, end: Date.now() - 1 }, { kind: 'yenlang', active: false, end: Date.now() + 60000 }, { kind: 'huyetsac', active: true, end: Date.now() + 60000 }]) {
    const f = fixture(activity);
    assert.equal(f.ns.YenLangUI.choice().disabled, true);
  }
});

test('Yen Lang published current-party run remains compatible with the reentry UI', () => {
  const f = fixture(null);
  f.ns.Gateway.party = { activeRunId: 'yl-current-party', members: [{ id: 'a' }, { id: 'b' }] };
  assert.equal(f.ns.YenLangUI.choice().label, 'Vào lại Yên Lãng Sơn');
  assert.equal(f.ns.YenLangUI.choice().disabled, false);
});
