const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
const start = source.indexOf('// Module #547:');
const end = source.indexOf('\n} catch (err)', start);
const block = source.slice(start, end);
const moduleSource = block.slice(block.indexOf('!function'));
const NOW = Date.parse('2033-05-01T05:00:00Z');

class Element {
  constructor(tag) {
    this.tagName = tag; this.children = []; this.attrs = {}; this.listeners = {}; this._text = '';
    this.style = {}; this.isConnected = true; this.className = '';
    this.classList = { toggle() {} };
  }
  set textContent(text) { this._text = String(text); this.children = []; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  set innerHTML(text) { assert.equal(text, ''); this._text = ''; this.children = []; }
  appendChild(child) { this.children.push(child); return child; }
  removeChild(child) { this.children.splice(this.children.indexOf(child), 1); return child; }
  setAttribute(name, value) { this.attrs[name] = value; }
  getAttribute(name) { return this.attrs[name]; }
  addEventListener(name, callback) { this.listeners[name] = callback; }
  click() { if (!this.disabled) this.listeners.click?.(); }
}

function nodes(root) { return [root, ...root.children.flatMap(nodes)]; }

function fixture(cachedSeason) {
  const sent = [], dialogs = [], captions = [];
  const original = { bd: Date.parse('2026-12-31T05:00:00Z'), gt: Date.parse('2026-12-31T17:00:00Z'), kt: Date.parse('2027-01-01T17:00:00Z') };
  const ns = {
    ITEMS: { linh_thach: { name: 'Linh Thạch' }, pha_canh_dan: { name: 'Phá Cảnh Đan' } },
    TanNien: {
      NAM: 2027,
      moc(value) { return value || original; },
      coHien(now, value) { const m = value || original; return now >= m.bd - 7 * 86400000 && now < m.kt + 2 * 86400000; },
      dangMo(now, value) { const m = value || original; return now >= m.bd && now < m.kt; },
      trangThai(now, value) { return now < value.bd ? 'chua' : now < value.kt ? 'mo' : 'het'; },
    },
    Gateway: { connected: true, tanNien: cachedSeason, cmd(command, payload, callback) { sent.push({ command, payload, callback }); } },
    HUD: {
      dialogOpen: true,
      openDialog(title, text, options) { this.dialogOpen = true; const element = new Element('dialog'); dialogs.push(element); options.content(element); },
      closeDialog() { this.dialogOpen = false; },
      setCaption(text) { captions.push(text); },
    },
  };
  class Clock extends Date { static now() { return NOW; } }
  const context = vm.createContext({ __ns_: ns, Date: Clock, Math, Number, Object, Array,
    document: { createElement: tag => new Element(tag), getElementById: () => null }, setInterval: () => 1 });
  vm.runInContext(moduleSource, context);
  ns.SuKienUI.open();
  return { ns, sent, dialogs, captions,
    reply(command, response) { const request = sent.findLast(request => request.command === command && !request.done); assert.ok(request); request.done = true; request.callback(response); },
    click(label) { const button = nodes(dialogs.at(-1)).find(node => node.tagName === 'button' && node.textContent === label); assert.ok(button, label); button.click(); },
    text() { return dialogs.at(-1).textContent; },
  };
}

function season(overrides = {}) {
  return { ok: true, enabled: true, nam: 2033, bd: NOW - 1000, gt: NOW + 3600000, kt: NOW + 86400000,
    phaoNgay: 12, toiThieu: 2, dem: 2, moc: [2], dat: 1, p: 2, m: 1, g: false, duCanhGioi: true,
    phanThuongMoc: [[{ id: 'linh_thach', n: 500 }]], phanThuongGt: [{ id: 'pha_canh_dan', n: 2 }], ...overrides };
}

test('event UI discovers a configured season outside the old calendar and renders actual reward quantities', () => {
  const f = fixture();
  assert.deepEqual(f.sent.map(request => request.command), ['sukien.xem', 'tanNien.xem']);
  assert.equal(nodes(f.dialogs[0]).filter(node => node.getAttribute('data-muc') === 'tannien').length, 0);
  f.reply('tanNien.xem', season());
  assert.match(f.text(), /Tân Niên 2033/);
  assert.match(f.text(), /Mỗi ngày nhận 12 Pháo Hoa/);
  assert.match(f.text(), /500 × Linh Thạch/);
  assert.match(f.text(), /2 × Phá Cảnh Đan/);
  assert.equal(f.ns.Gateway.tanNien.bd, NOW - 1000);
});

test('event UI can switch both actual cumulative boards and shows their direct reward rules', () => {
  const f = fixture();
  const board = (title, name, amount) => ({ local: true, scope: 'lifetime', trangThai: 'mo', ten: title,
    moc: 'Tích lũy trên máy chủ', luat: 'Phần thưởng nhận ngay khi giao dịch.', ds: [{ ten: name, so: amount, la: true }], hang: 1, so: amount });
  f.reply('sukien.xem', { ok: true, hacThi: board('Bảng Hắc Thị', 'Người Bán', 42), vanTieu: board('Bảng Vận Tiêu', 'Người Giao', 500) });
  f.click('Sự Kiện');
  assert.match(f.text(), /Người Bán/); assert.match(f.text(), /Tích lũy trên máy chủ · Đang mở/);
  assert.doesNotMatch(f.text(), /20\/11|đang chốt bảng|Top 30 nhận/);
  f.click('Vận Tiêu'); assert.match(f.text(), /Bảng Vận Tiêu/); assert.match(f.text(), /Người Giao/);
  f.click('Phần Thưởng');
  assert.match(f.text(), /Phần thưởng nhận trực tiếp/);
  assert.doesNotMatch(f.text(), /20.000|Hậu Kỳ|đang chốt bảng/);
});

test('season fetch failures show their reason and late replies cannot reopen a closed dialog', () => {
  const f = fixture();
  f.reply('tanNien.xem', { ok: false, why: 'Túi đã đầy. Dọn túi rồi mở lại.' });
  assert.deepEqual(f.captions, ['Túi đã đầy. Dọn túi rồi mở lại.']);
  f.ns.SuKienUI.close();
  f.reply('sukien.xem', { ok: true, hacThi: {} });
  assert.equal(f.ns.HUD.dialogOpen, false);
  assert.equal(f.dialogs.length, 1);
});

test('a disabled season removes the cached tab and custom realm names come from the server', () => {
  const f = fixture(season());
  f.reply('tanNien.xem', season({ enabled: false }));
  assert.equal(nodes(f.dialogs[0]).filter(node => node.getAttribute('data-muc') === 'tannien').length, 0);
  const g = fixture();
  g.reply('tanNien.xem', season({ duCanhGioi: false, tenCanhGioi: 'Trúc Cơ tầng 1' }));
  assert.match(g.text(), /Cần đạt Trúc Cơ tầng 1/);
});

test('login state discovers future server seasons once, after the original calendar has expired', () => {
  const gatewaySource = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');
  const from = gatewaySource.indexOf('    function ke(t)');
  const to = gatewaySource.indexOf('\n    function Ie(t)', from);
  assert.ok(from >= 0 && to > from);
  const sent = [], markers = [], saves = [];
  const ns = { CONFIG: { PROGRESS_KEY: 'progress' }, Quest: { load() {} },
    Utils: { store: { set(key, save) { saves.push({ key, save }); } } },
    TanNien: { KET_THUC: Date.parse('2027-01-02T00:00:00Z'), HIEN_SAU: 86400000 },
    TanNienFX: { datMoc(schedule) { markers.push(schedule); } },
  };
  const gateway = { cmd(name, payload, callback) { sent.push({ name, payload, callback }); } };
  class Clock extends Date { static now() { return NOW; } }
  const context = vm.createContext({ e: ns, n: gateway, Te: null, xe: null, ee: null, Date: Clock });
  vm.runInContext(gatewaySource.slice(from, to), context);
  context.ke({ save: { realm: 'luyen_khi_7' } });
  context.ke({ save: { realm: 'luyen_khi_7', stones: 100 } });
  assert.equal(gateway.ready, true); assert.equal(saves.length, 2);
  assert.equal(sent.length, 1); assert.equal(sent[0].name, 'tanNien.xem');
  const reply = season(); sent[0].callback(reply);
  assert.equal(gateway.tanNien, reply); assert.deepEqual(markers, [reply]);
});
