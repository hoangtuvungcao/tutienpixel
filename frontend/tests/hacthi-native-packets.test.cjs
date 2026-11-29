const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function fixture() {
  let now = 1_000_000;
  const opened = [];
  class Clock extends Date { static now() { return now; } }
  const ns = { HacThi: {}, TuiMuFX: { bacMinh: 0, khui: (hang, bac) => opened.push({ hang, bac }) } };
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
  const start = source.indexOf('// Module #494:');
  assert.notEqual(start, -1);
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  vm.runInContext(block.slice(block.indexOf('!function')), vm.createContext({ __ns_: ns, Date: Clock, Math }));
  return { ns, opened, advance: ms => { now += ms; } };
}

test('native HacThi raid packet advances from 60 second warning through 10 minute closure', () => {
  const f = fixture();
  f.ns.HacThiUI.nhan({ op: 'hacthi', act: 'kham', kham: { bao: 60000, conMs: 660000, local: true } });
  assert.equal(f.ns.HacThiUI.dangKham(), false);
  f.advance(59999);
  assert.equal(f.ns.HacThiUI.dangKham(), false);
  f.advance(1);
  assert.equal(f.ns.HacThiUI.dangKham(), true);
  f.advance(599999);
  assert.equal(f.ns.HacThiUI.dangKham(), true);
  f.advance(1);
  assert.equal(f.ns.HacThiUI.dangKham(), false);
});

test('native HacThi reconnect and clear packets recover and clear raid status', () => {
  const f = fixture();
  f.ns.HacThiUI.nhan({ op: 'hacthi', act: 'kham', kham: { bao: 0, conMs: 300000 } });
  assert.equal(f.ns.HacThiUI.dangKham(), true);
  f.ns.HacThiUI.nhan({ op: 'hacthi', act: 'kham', kham: null });
  assert.equal(f.ns.HacThiUI.dangKham(), false);
});

test('native cargo glow and bundle opening packets reach the existing TuiMu presentation', () => {
  const f = fixture();
  f.ns.HacThiUI.nhan({ op: 'hacthi', act: 'sang', bac: 1 });
  assert.equal(f.ns.TuiMuFX.bacMinh, 1);
  const hang = [['linh_ngu', 3]];
  f.ns.HacThiUI.nhan({ op: 'hacthi', act: 'khui', hang, bac: 1 });
  assert.deepEqual(f.opened, [{ hang, bac: 1 }]);
  f.ns.HacThiUI.nhan({ op: 'hacthi', act: 'sang', bac: 0 });
  assert.equal(f.ns.TuiMuFX.bacMinh, 0);
});
