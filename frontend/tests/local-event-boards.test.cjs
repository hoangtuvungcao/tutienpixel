const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

class Element {
  constructor(tag) {
    this.tagName = tag; this.children = []; this.listeners = {}; this.attributes = {};
    this.disabled = false; this.isConnected = true; this._text = ''; this._classes = new Set();
    this.classList = {
      add: (...names) => names.forEach(name => this._classes.add(name)),
      remove: (...names) => names.forEach(name => this._classes.delete(name)),
      toggle: (name, on) => on ? this._classes.add(name) : this._classes.delete(name),
    };
  }
  set className(value) { this._classes = new Set(value.split(/\s+/).filter(Boolean)); }
  get className() { return [...this._classes].join(' '); }
  set textContent(value) { this._text = String(value); this.children = []; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  set innerHTML(value) { assert.equal(value, ''); this._text = ''; this.children = []; }
  appendChild(child) { this.children.push(child); return child; }
  addEventListener(name, callback) { this.listeners[name] = callback; }
  setAttribute(name, value) { this.attributes[name] = String(value); }
  getAttribute(name) { return this.attributes[name] ?? null; }
  click() { if (!this.disabled) this.listeners.click?.(); }
}

function elements(root) { return [root, ...root.children.flatMap(elements)]; }
function button(root, pattern) {
  const found = elements(root).find(element => element.tagName === 'button' && pattern.test(element.textContent));
  assert.ok(found, `missing button ${pattern}: ${root.textContent}`);
  return found;
}

function board(name, value, rank) {
  return {
    local: true, scope: 'lifetime', trangThai: 'mo', batDau: 0, ketThuc: 0,
    ten: name, moc: 'Tích lũy trên máy chủ', luat: 'Luật local do máy chủ cung cấp.',
    qua: [], daChot: false, hang: rank, so: value,
    ds: [{ ten: `${name} player`, so: value, la: true }],
  };
}

function fixture(reply = {
  ok: true, local: true,
  hacThi: board('Bảng Hắc Thị local', 42, 1),
  vanTieu: board('Bảng Vận Tiêu local', 500, 2),
}) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
  const start = source.indexOf('// Module #547:');
  assert.notEqual(start, -1);
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  const sent = []; let root;
  const legacy = {
    BAT_DAU: 1, KET_THUC: 2, TOP: 1,
    trangThai: () => 'dong', PHAN_THUONG: { 1: [{ id: 'legacy_public_reward', n: 1 }] },
  };
  const ns = {
    TopHacThi: legacy, TopVanTieu: legacy,
    ITEMS: { legacy_public_reward: { name: 'OLD PUBLIC REWARD MUST NOT SHOW' } },
    Gateway: { connected: true, cmd(command, payload, callback) { sent.push({ command, payload }); callback(reply); } },
    HUD: { dialogOpen: true, openDialog(title, text, options) { root = new Element('dialog'); options.content(root); } },
  };
  vm.runInNewContext(block.slice(block.indexOf('!function')), {
    __ns_: ns, document: { createElement: tag => new Element(tag), getElementById: () => null }, setInterval() {},
  });
  ns.SuKienUI.open();
  button(root, /^Sự Kiện$/).click();
  return { ui: ns.SuKienUI, root, sent };
}

test('local event table displays authoritative lifetime labels without obsolete seasonal dates or countdown', () => {
  const { root, sent } = fixture();
  assert.deepEqual(JSON.parse(JSON.stringify(sent)), [{ command: 'sukien.xem', payload: {} }]);
  assert.match(root.textContent, /Bảng Hắc Thị local/);
  assert.match(root.textContent, /Tích lũy trên máy chủ/);
  assert.match(root.textContent, /Luật local do máy chủ cung cấp/);
  assert.match(root.textContent, /Hạng của bạn: 1/);
  assert.doesNotMatch(root.textContent, /20\/11|22\/11|25\/10|01\/11|Còn 0 phút|Top 30 nhận quà|ai đạt trước/);
});

test('both local activity boards are selectable and expose their own rows and personal ranks', () => {
  const { root } = fixture();
  button(root, /Vận Tiêu/).click();
  assert.match(root.textContent, /Bảng Vận Tiêu local player/);
  assert.match(root.textContent, /500 LT/);
  assert.match(root.textContent, /Hạng của bạn: 2/);
  assert.doesNotMatch(root.textContent, /Bảng Hắc Thị local player/);
  button(root, /Hắc Thị/).click();
  assert.match(root.textContent, /Bảng Hắc Thị local player/);
  assert.match(root.textContent, /42 điểm/);
});

test('local lifetime boards never advertise recovered public seasonal reward tables', () => {
  const { root } = fixture();
  button(root, /^Phần Thưởng$/).click();
  assert.doesNotMatch(root.textContent, /OLD PUBLIC REWARD|Vũ khí Hậu Kỳ|Bách Quỷ Dạ Hành|Quà bán được/);
  assert.match(root.textContent, /không.*(?:quà|thưởng)|chưa.*(?:quà|thưởng)|nhận ngay/i);
});

test('a closed or unavailable server board does not inherit public reward or progress promises', () => {
  const { root } = fixture({ ok: true, local: true, hacThi: null, vanTieu: null });
  assert.match(root.textContent, /Máy chủ chưa mở sự kiện này/);
  assert.doesNotMatch(root.textContent, /Top 30 nhận quà|ai đạt trước/);
  const rewards = elements(root).find(element => element.tagName === 'button' && element.textContent === 'Phần Thưởng');
  rewards?.click();
  assert.doesNotMatch(root.textContent, /OLD PUBLIC REWARD/);
});
