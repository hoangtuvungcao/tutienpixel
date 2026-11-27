const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function legacy(file, number) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8');
  const start = source.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1);
  const end = source.indexOf('\n} catch (err)', start);
  const block = source.slice(start, end);
  return block.slice(block.indexOf('!function'));
}

class Element {
  constructor(tag) {
    this.tagName = tag; this.children = []; this.listeners = {}; this.className = '';
    this.disabled = false; this._text = ''; this.classList = { add: (c) => { this.className += ` ${c}`; } };
  }
  set textContent(value) { this._text = String(value); for (const c of this.children) c.parent = null; this.children = []; }
  get textContent() { return this._text + this.children.map((c) => c.textContent).join(''); }
  get firstChild() { return this.children[0]; }
  get isConnected() { return this.root || Boolean(this.parent?.isConnected); }
  appendChild(child) { child.parent = this; this.children.push(child); return child; }
  addEventListener(type, callback) { this.listeners[type] = callback; }
  setAttribute(name, value) { this[name] = String(value); }
  focus() {}
  remove() { if (this.parent) this.parent.children = this.parent.children.filter((c) => c !== this); this.parent = null; }
  querySelector(selector) {
    const name = selector.slice(1);
    for (const child of this.children) {
      if (child.className.split(' ').includes(name)) return child;
      const nested = child.querySelector(selector); if (nested) return nested;
    }
    return null;
  }
  click() { if (!this.disabled) this.listeners.click?.({ target: this }); }
}

function fixture() {
  const sent = [];
  const body = new Element('body'); body.root = true;
  const ns = { Progress: { stones: 1_000_000, realmId: 'luyen_khi_1' }, ITEMS: {
    linh_ngu: { name: 'Linh Ngư', grade: 'Linh phẩm' },
  }, HUD: { dialogOpen: true, openDialog(title, text, opts) {
    const root = new Element('div'); body.appendChild(root);
    const box = new Element('div'); root.appendChild(box); opts.content(box, root);
  } } };
  const storage = new Map();
  const context = vm.createContext({ __ns_: ns, Math, Date,
    document: { createElement: (tag) => new Element(tag), body, contains: (e) => e.isConnected },
    localStorage: { getItem: (k) => storage.get(k), setItem: (k, v) => storage.set(k, v) },
    setInterval: () => 1, clearInterval() {}, setTimeout: (cb) => cb() });
  vm.runInContext(legacy('03_cultivation_and_game_systems.js', 73), context);
  vm.runInContext(legacy('08_entities_network_and_gateway.js', 469), context);
  ns.DauGiaUI.open({ name: 'Đấu Giá Các' }, { cmd(name, payload, callback) { sent.push({ name, payload, callback }); } });
  const now = Date.now();
  const lot = { ma: 'auction:public:1', itemId: 'linh_ngu', n: 10, giaKhoi: 1000, buoc: 50,
    toiThieu: 1000, batDau: now - 60000, ketThuc: now + 1800000, canhGioi: null, khoa: true,
    trangThai: 'mo', dan: null, cuaToi: false, soLan: 0, luotGan: [], xong: null };
  const packet = { ok: true, bayGio: now, mo: [lot.ma], phien: [lot], daChot: [], cho: null };
  assert.equal(sent[0].name, 'daugia.xem'); sent.shift().callback(packet);
  return { ns, sent, body, lot, packet, ctx: ns.DauGiaUI._ctx };
}

test('real auction UI renders the server lot, sends ma/gia/requestId, and applies the leading bid', () => {
  const f = fixture();
  assert.match(f.ctx.list.textContent, /Linh Ngư/);
  assert.match(f.ctx.list.textContent, /Còn/);
  f.ctx.list.children[0].click();
  assert.equal(f.ctx.chiTiet.input.value, '1000');
  assert.equal(f.ctx.chiTiet.tra.disabled, false);
  f.ctx.chiTiet.tra.click();
  const bid = f.sent.shift(); assert.equal(bid.name, 'daugia.tra');
  assert.equal(bid.payload.ma, f.lot.ma); assert.equal(bid.payload.gia, 1000);
  assert.match(bid.payload.requestId, /^dg\d+-/);
  const updated = { ...f.lot, cuaToi: true, dan: { ten: 'Bạn', gia: 1000 }, toiThieu: 1050, soLan: 1,
    luotGan: [{ ten: 'Bạn', gia: 1000 }] };
  bid.callback({ ok: true, phien: updated, toast: 'Đã trả giá.' });
  assert.equal(f.ctx.chiTiet.tra.disabled, true);
  assert.equal(f.ctx.chiTiet.tra.textContent, 'Ngươi đang dẫn');
  assert.match(f.ctx.list.textContent, /Ngươi dẫn/);
  assert.match(f.ctx.chiTiet.luot.textContent, /Bạn/);
});

test('real auction UI renders offline refunds and rewards, claims, then refreshes', () => {
  const f = fixture();
  f.ns.DauGiaUI.coPhien([f.lot.ma], {});
  const refresh = f.sent.shift(); assert.equal(refresh.name, 'daugia.xem');
  refresh.callback({ ...f.packet, cho: { stones: 1000, items: [['linh_ngu', 10]] },
    daChot: [{ ...f.lot, trangThai: 'het', xong: 'xong', dan: { ten: 'Người thắng', gia: 1050 } }] });
  assert.match(f.ctx.cho.textContent, /Chờ nhận/); assert.match(f.ctx.cho.textContent, /Linh Ngư x10/);
  assert.match(f.ctx.chot.textContent, /Người thắng/);
  const claimButton = f.ctx.cho.children[0].children.find((e) => e.tagName === 'button');
  claimButton.click(); const claim = f.sent.shift(); assert.equal(claim.name, 'daugia.nhan');
  assert.deepEqual(Object.keys(claim.payload), []);
  claim.callback({ ok: true, stones: 1000, items: [{ itemId: 'linh_ngu', n: 10, khoa: true }] });
  assert.equal(f.sent.shift().name, 'daugia.xem');
});

test('real auction UI respects upcoming, minimum steps, ceiling and large safe wallet balances', () => {
  const f = fixture(); const rules = f.ns.DauGia;
  assert.equal(rules.giaToiThieu({ ...f.lot, dan: { gia: 100000 } }), 103000);
  assert.equal(rules.xetTra(f.ns, { ...f.lot, dan: { gia: 100000 } }, 102999, null, Date.now()).ok, false);
  assert.equal(rules.xetTra(f.ns, { ...f.lot, batDau: Date.now() + 60000 }, 1000, null, Date.now()).ok, false);
  assert.equal(rules.chamTran({ ...f.lot, dan: { gia: 100000000 } }), true);
  f.ns.Progress.stones = 3_000_000_000;
  f.ns.DauGiaUI.coPhien([f.lot.ma], {}); f.sent.shift().callback(f.packet);
  assert.match(f.ctx.head.textContent, /3[.,]000[.,]000[.,]000/);
  assert.doesNotMatch(f.ctx.head.textContent, /-/);
  for (const balance of [Infinity, -1, Number.MAX_VALUE]) {
    f.ns.Progress.stones = balance;
    f.ns.DauGiaUI.coPhien([f.lot.ma], {}); f.sent.shift().callback(f.packet);
    const expected = Number.isFinite(balance) ? Math.min(Number.MAX_SAFE_INTEGER, Math.max(0, Math.floor(balance))) : 0;
    assert.equal(f.ctx.head.textContent, `Hầu bao ${rules.fmt(expected)} LT`);
  }
});
