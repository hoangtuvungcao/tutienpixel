const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
const start = source.indexOf('// Module #494: HacThiUI');
assert.notEqual(start, -1);
const block = source.slice(start, source.indexOf('\n} catch (err)', start));

function fixture() {
  const ns = {};
  vm.runInNewContext(block.slice(block.indexOf('!function')), {
    __ns_: ns, document: { body: null }, window: {},
    Date, Math, Number, setInterval() {}, setTimeout() {},
  });
  return ns.HacThiUI;
}

test('HacThi native UI quotes the selected batch from server marginal totals', () => {
  const ui = fixture();
  const row = { gia: 100, con: 3, giaLo: [0, 100, 197, 292] };
  assert.deepEqual(JSON.parse(JSON.stringify(ui.baoGiaLo(row, '3'))), { total: 292, phieu: 11.68, lt: 58 });
  assert.equal(ui.baoGiaLo(row, 1).phieu, 4);
  assert.notEqual(ui.baoGiaLo(row, 3).total, row.gia * 3, 'bulk selling uses the declining server quote');
});

test('HacThi batch preview rejects unavailable and malformed quantities or quotes', () => {
  const ui = fixture();
  const row = { con: 2, giaLo: [0, 100, 197] };
  for (const quantity of [0, -1, 1.5, 3, NaN, Infinity, 'no']) assert.equal(ui.baoGiaLo(row, quantity), null);
  for (const row of [null, {}, { con: 2, giaLo: [0, -1] }, { con: 2, giaLo: [0, 1.5] }])
    assert.equal(ui.baoGiaLo(row, 1), null);
});
