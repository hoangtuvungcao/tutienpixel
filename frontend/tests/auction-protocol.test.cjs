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
  const sent = [], dialogs = [], captions = [];
  const body = new Element('body'); body.root = true;
  const ns = { Progress: { stones: 1_000_000, realmId: 'luyen_khi_1' }, ITEMS: {
    linh_ngu: { name: 'Linh Ngư', grade: 'Linh phẩm' },
  }, HUD: { dialogOpen: true, setCaption(text) { captions.push(text); }, openDialog(title, text, opts) {
    dialogs.push({ title, text, opts });
    if (opts?.choices) return;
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
  return { ns, sent, body, lot, packet, dialogs, captions, context, ctx: ns.DauGiaUI._ctx };
}

function attachHacThi(f) {
  f.ns.HacThi = { NPC_DAU_GIA: 'mac_tam_nuong' };
  f.ns.Gateway = { connected: true, ready: true, cmd(name, payload, callback) { f.sent.push({ name, payload, callback }); } };
  vm.runInContext(legacy('09_hud_and_modal_controllers.js', 494), f.context);
}

test('Hắc Thị NPC opens the shared Linh Thạch auction and rejected bids never show success', () => {
  const f = fixture(); attachHacThi(f);
  assert.equal(f.ns.HacThiUI.chanNpc({ id: 'mac_tam_nuong', name: 'Mặc Tam Nương' }), true);
  const npc = f.dialogs.at(-1);
  assert.match(npc.text, /công khai bằng Linh Thạch/);
  assert.doesNotMatch(npc.text, /phiếu kín/);
  npc.opts.choices[0].onChoose();
  const route = f.sent.shift(); assert.equal(route.name, 'hacthi.dauGia');
  route.callback({ ok: true, dauGia: { mo: true, route: 'daugia', currency: 'stones', mode: 'open' } });
  const refresh = f.sent.shift(); assert.equal(refresh.name, 'daugia.xem');
  refresh.callback(f.packet);
  const ctx = f.ns.DauGiaUI._ctx;
  assert.notEqual(ctx, f.ctx);
  assert.match(ctx.head.textContent, /LT/);
  ctx.list.children[0].click(); ctx.chiTiet.tra.click();
  const bid = f.sent.shift(); assert.equal(bid.name, 'daugia.tra');
  assert.equal(bid.payload.ma, f.lot.ma); assert.equal(bid.payload.gia, 1000);
  bid.callback({ ok: false, why: 'Giá vừa được người khác nâng.' });
  assert.equal(ctx.chiTiet.bao.textContent, 'Giá vừa được người khác nâng.');
  assert.doesNotMatch(ctx.list.textContent, /Ngươi dẫn/);
  assert.doesNotMatch(ctx.chiTiet.bao.textContent, /Đã trả giá/);
  assert.equal(f.sent.length, 0);
});

test('Hắc Thị entry failures or mismatched currency cannot open or submit auction bids', () => {
  const f = fixture(); attachHacThi(f);
  for (const reply of [
    { ok: false, why: 'Đang bị giam.' },
    { ok: true, dauGia: { mo: false, route: 'daugia', currency: 'stones', mode: 'open' } },
    { ok: true, dauGia: { mo: true, route: 'daugia', currency: 'hac_phieu', mode: 'open' } },
    { ok: true },
  ]) {
    const count = f.dialogs.length;
    f.ns.HacThiUI.moDauGia();
    const route = f.sent.shift(); assert.equal(route.name, 'hacthi.dauGia'); route.callback(reply);
    assert.equal(f.sent.length, 0); assert.equal(f.dialogs.length, count);
    assert.equal(f.ns.DauGiaUI._ctx, f.ctx);
  }
  assert.equal(f.captions[0], 'Đang bị giam.');
  assert.equal(f.captions.at(-1), 'Máy chủ chưa xác nhận được phiên đấu giá.');
  f.ns.Gateway.connected = false;
  f.ns.HacThiUI.moDauGia();
  assert.equal(f.sent.length, 0);
  assert.equal(f.captions.at(-1), 'Đấu giá cần nối được máy chủ.');
});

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
