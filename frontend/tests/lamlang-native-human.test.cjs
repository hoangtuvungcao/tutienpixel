const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
const start = source.indexOf('// Module #534: LamLangUI');
assert.notEqual(start, -1);
const block = source.slice(start, source.indexOf('\n} catch (err)', start));
const moduleSource = block.slice(block.indexOf('!function'));

function fixture(storage = new Map(), storageUnavailable = false) {
  const dialogs = [], sent = [], callbacks = [], timers = [];
  const sessionStorage = {
    getItem(key) { if (storageUnavailable) throw new Error('storage unavailable'); return storage.get(key) ?? null; },
    setItem(key, value) { if (storageUnavailable) throw new Error('storage unavailable'); storage.set(key, value); },
  };
  const ns = {
    Auth: { user: { id: 'account-a' } },
    LamLang: { MAP: 'lam_lang', CHIEN_HUAN: 'chien_huan', DONG_SAU_MS: 15000 },
    SceneWorld: { map: { data: { id: 'tan_vien' } } },
    Gateway: { ready: true, socket: {}, cmd(command, payload, callback) {
      sent.push({ command, payload }); callbacks.push(callback);
    } },
    HUD: { openDialog(title, text, options) { dialogs.push({ title, text, options }); }, setCaption() {} },
  };
  vm.runInNewContext(moduleSource, { __ns_: ns, window: { sessionStorage }, document: { body: null },
    Date, Math, setInterval() {}, setTimeout(callback, delay) { timers.push({ callback, delay }); } });
  return { ns, storage, dialogs, sent, callbacks, timers, packet: packet => ns.LamLangUI.onGoi(packet) };
}

function result(extra = {}) {
  return { op: 'lamlang', k: 'ket', nativeLamLang: true, runId: 'lamlang-human-1',
    resultId: 'lamlang-human-1:finish', daNhan: true, kq: 'thang', lyDo: 'Đã hạ Tà Soái',
    thuong: { linhThach: 1500, chienHuan: 35, tuVi: 4200, congHien: 80 },
    buff: { exp: 0.1, drop: 0.15, gio: 24 }, ...extra };
}

test('the first paid native result displays all earned quantities and the guild buff', () => {
  const f = fixture(); f.packet(result());
  assert.equal(f.dialogs.length, 1);
  assert.equal(f.dialogs[0].title, 'Giữ Trọn Linh Mạch');
  for (const text of ['+1500 Linh Thạch', '+35 Chiến Huân', '+4200 Tu Vi', '+80 Cống Hiến',
    '+10% Đạo Hạnh', '+15% rơi đồ', '24 giờ', '15 giây']) assert.ok(f.dialogs[0].text.includes(text), text);
  assert.doesNotMatch(f.dialogs[0].text, /Hôm nay đạo hữu đã nhận thưởng/);
  assert.equal(f.sent.length, 0, 'a result display must never request another reward');
});

test('repeated and reconnect result packets open one dialog per account/run/result identity', () => {
  const f = fixture(); f.packet(result());
  f.packet(result({ daNhan: false }));
  f.ns.Gateway.socket = {}; f.packet(result());
  assert.equal(f.dialogs.length, 1, 'neither replay nor a new socket reopens the result');
  const reloaded = fixture(f.storage); reloaded.packet(result());
  assert.equal(reloaded.dialogs.length, 0, 'the same tab retains the displayed receipt after reload');
  reloaded.packet(result({ resultId: 'lamlang-human-1:other-result' }));
  assert.equal(reloaded.dialogs.length, 1, 'a distinct result is still visible');
  reloaded.packet(result({ runId: 'lamlang-human-2' }));
  assert.equal(reloaded.dialogs.length, 2, 'a distinct run is still visible');
  reloaded.ns.Auth.user.id = 'account-b'; reloaded.packet(result());
  assert.equal(reloaded.dialogs.length, 3, 'another account has its own receipt');
  reloaded.ns.Auth.user.id = 'account-a'; reloaded.packet(result());
  assert.equal(reloaded.dialogs.length, 3, 'returning to the first account preserves its receipt');
});

test('result dedupe survives blocked storage and retains legacy packets without stable identities', () => {
  const f = fixture(new Map(), true); f.packet(result()); f.packet(result());
  assert.equal(f.dialogs.length, 1, 'memory receipts work when browser storage is blocked');
  f.packet(result({ runId: undefined, resultId: undefined, thuong: undefined }));
  assert.equal(f.dialogs.length, 2); assert.match(f.dialogs[1].text, /đã nhận thưởng/);
  f.packet(result({ runId: undefined, resultId: undefined, kq: 'thua', daNhan: false,
    thuong: { linhThach: 0, chienHuan: 5, tuVi: 0, congHien: 0 } }));
  assert.equal(f.dialogs.length, 3); assert.equal(f.dialogs[2].title, 'Lãm Làng Thất Thủ');
  assert.match(f.dialogs[2].text, /\+5 Chiến Huân/);
});

test('the actual native cage interaction sends propId and finishes its server channel once', () => {
  const f = fixture(); f.ns.SceneWorld.map.data.id = 'lam_lang';
  f.ns.LamLangUI.st = { runId: 'lamlang-human-1', trongBiCanh: true, gd: 'song_tuyen',
    lao: [{ id: 'll_lao_2', tt: 'giam' }] };
  assert.equal(f.ns.LamLangUI.interact({ type: 'll_lao', id: 'll_lao_2' }), true);
  assert.equal(f.sent[0].command, 'lamlang.moLao');
  assert.deepEqual(JSON.parse(JSON.stringify(f.sent[0].payload)), { propId: 'll_lao_2' });
  f.callbacks.shift()({ ok: true, channel: 2000 });
  assert.equal(f.timers[0].delay, 2120); f.timers.shift().callback();
  assert.equal(f.sent.length, 2); assert.equal(f.sent[1].command, 'lamlang.moLao');
  assert.deepEqual(JSON.parse(JSON.stringify(f.sent[1].payload)), { propId: 'll_lao_2', phase: 'finish' });
  f.callbacks.shift()({ ok: true }); assert.equal(f.timers.length, 0);
});
