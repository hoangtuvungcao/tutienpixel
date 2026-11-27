const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function moduleSource(file, number) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8');
  const start = source.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1);
  const end = source.indexOf('\n} catch (err)', start);
  const block = source.slice(start, end);
  return block.slice(block.indexOf('!function'));
}

class Element {
  constructor(tag) { this.tagName = tag; this.children = []; this.className = ''; this.listeners = {}; this.disabled = false; this._text = ''; }
  set textContent(text) { this._text = String(text); this.children = []; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  appendChild(child) { this.children.push(child); return child; }
  addEventListener(name, callback) { this.listeners[name] = callback; }
  click() { if (!this.disabled) this.listeners.click?.({ target: this }); }
}

function fixture(result) {
  const sent = [], dialogs = [];
  const ns = {
    SceneWorld: { map: { data: { id: 'dong_mach_ngam' } } },
    Gateway: { ready: true, cmd(cmd, payload, callback) { sent.push({ cmd, payload }); callback(result); } },
    HUD: { openDialog(title, text, options) {
      const element = new Element('dialog'); dialogs.push({ title, text, element }); options?.content(element);
    } },
  };
  const context = vm.createContext({ __ns_: ns, Math, Date,
    document: { createElement: tag => new Element(tag), body: new Element('body') },
    setInterval: () => 1, clearInterval() {}, setTimeout: () => 1,
  });
  vm.runInContext(moduleSource('03_cultivation_and_game_systems.js', 74), context);
  vm.runInContext(moduleSource('09_hud_and_modal_controllers.js', 542), context);
  ns.HuThienUI.moNpc({ name: 'Thủ Điện Sỹ Sách' });
  return { ns, sent, dialogs };
}

function allElements(root) { return [root, ...root.children.flatMap(allElements)]; }

test('real HuThien NPC renders the server closure reason during the scheduled open period and keeps entry disabled', () => {
  const now = Date.parse('2026-11-26T20:20:00+07:00');
  const reason = 'Sỹ Sách Điện chưa mở trên máy chủ này: chưa có sổ phiên và đội hình quái được xác minh.';
  const f = fixture({ ok: true, ht: {
    serverNow: now, gd: 'MO', chiDoc: true, lyDoDong: reason, moCua: false, conNhan: false,
    coBang: false, bang: [], toi: { coTong: true, tongTen: 'Tông Kiểm Thử', ly: 'chua_co_bang' },
    ky: { batDauLuc: now - 4 * 60000, baoLuc: now - 20 * 60000, dongCuaLuc: now + 16 * 60000, ketThucLuc: now + 26 * 60000 },
  } });
  const dialog = f.dialogs[0].element;
  assert.match(dialog.textContent, /chưa có sổ phiên và đội hình quái/);
  assert.match(dialog.textContent, /chưa tạo danh sách tông/);
  assert.doesNotMatch(dialog.textContent, /Đang mở · nhận người/);
  assert.doesNotMatch(dialog.textContent, /Danh sách tông đã chốt/);
  const entry = allElements(dialog).find(element => element.className.split(' ').includes('htd-vao'));
  assert.ok(entry); assert.equal(entry.disabled, true); entry.click();
  assert.deepEqual(f.sent.map(message => message.cmd), ['huthien.xem']);
});

test('real HuThien NPC displays a failed status response without creating a false activity dialog', () => {
  const f = fixture({ ok: false, why: 'Không đọc được trạng thái hoạt động.' });
  assert.equal(f.dialogs[0].text, 'Không đọc được trạng thái hoạt động.');
  assert.equal(f.dialogs[0].element.children.length, 0);
  assert.deepEqual(f.sent.map(message => message.cmd), ['huthien.xem']);
});
