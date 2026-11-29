const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

class Element {
  constructor(tag) {
    this.tagName = tag; this.children = []; this.className = ''; this.dataset = {}; this.style = { setProperty() {} }; this._text = ''; this.disabled = false;
    const set = (name, value) => { const classes = new Set(this.className.split(/\s+/).filter(Boolean)); value ? classes.add(name) : classes.delete(name); this.className = [...classes].join(' '); return value; };
    this.classList = { contains: name => this.className.split(/\s+/).includes(name), add: (...names) => names.forEach(name => set(name, true)), remove: (...names) => names.forEach(name => set(name, false)), toggle: (name, value) => set(name, value ?? !this.classList.contains(name)) };
  }
  appendChild(child) { child.parentNode = this; this.children.push(child); return child; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  set textContent(value) { this._text = String(value); this.children = []; }
  set innerHTML(value) {
    this.children = []; this._text = ''; const stack = [this];
    for (const token of String(value).match(/<[^>]+>|[^<]+/g) || []) {
      if (token.startsWith('</')) { stack.pop(); continue; }
      if (!token.startsWith('<')) { stack.at(-1)._text += token; continue; }
      const child = new Element(token.match(/^<([\w-]+)/)[1]);
      for (const [, key, text] of token.matchAll(/([\w-]+)="([^"]*)"/g)) child.setAttribute(key, text);
      stack.at(-1).appendChild(child); if (!/\/>$/.test(token) && !/^<(input|img|br)\b/.test(token)) stack.push(child);
    }
  }
  setAttribute(key, text) { if (key === 'class') this.className = text; else if (key.startsWith('data-')) this.dataset[key.slice(5)] = text; else this[key] = text; }
  addEventListener(event, callback) { this[`on${event}`] = callback; }
  querySelectorAll(selector) { return all(this).filter(child => child !== this && matches(child, selector)); }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  click() { if (!this.disabled) this.onclick?.({ target: this }); }
  getBoundingClientRect() { return { width: 0, height: 0 }; }
}
function all(root) { return [root, ...root.children.flatMap(all)]; }
function matches(element, selector) {
  const pieces = selector.split(/\s+/), end = pieces.pop();
  if (pieces.length) { let ancestor = element.parentNode; while (ancestor && !matches(ancestor, pieces.join(' '))) ancestor = ancestor.parentNode; if (!ancestor) return false; }
  const attr = /\[([\w-]+)\]/.exec(end); if (attr && !(attr[1].startsWith('data-') ? attr[1].slice(5) in element.dataset : attr[1] in element)) return false;
  const plain = end.replace(/\[[^\]]+\]/g, ''); return plain.startsWith('#') ? element.id === plain.slice(1) : plain.startsWith('.') ? element.classList.contains(plain.slice(1)) : element.tagName === plain;
}
function fixture() {
  const body = new Element('body'), sent = [], replies = Object.create(null);
  const ns = { TamLo: { MAP: 'tam_lo', DOI: [{ ten: 'Xanh' }, { ten: 'Đỏ' }], DIEM_ID: 'diem_tam_lo', DIEM_TEN: 'Điểm Tam Lộ', DAU_HANG: { MO_SAU: 600000 }, QUAY_DOI: [{ id: 'test_item', gia: 2 }], THUONG_THANG: { diem: 10 }, THUONG_THUA: { diem: 5 }, lich: () => ({ id: 'public', giaiDoan: 'CHUA_MO' }), bangCua: () => ({ bang: 'luyen_khi' }), dem: n => String(n), gioDoc: () => '' },
    SceneWorld: { player: { realmId: 'luyen_khi_7', x: 320, y: 320 }, map: { data: { id: 'tan_vien' } } },
    Gateway: { ready: true, tamLo(act, payload, callback) { sent.push({ act, payload }); callback?.(replies[act] || { ok: true }); } } };
  const document = { body, createElement: tag => new Element(tag), querySelector: selector => all(body).find(el => matches(el, selector)) || null, querySelectorAll: selector => all(body).filter(el => matches(el, selector)), getElementById: id => all(body).find(el => el.id === id) || null };
  const window = { innerWidth: 1280, innerHeight: 720, addEventListener() {}, localStorage: { getItem() { return null; }, removeItem() {}, setItem() {} } };
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/08_entities_network_and_gateway.js'), 'utf8'); const start = source.indexOf('// Module #482: TamLoUI'); const end = source.indexOf('\n} catch (err)', start); const block = source.slice(start, end); vm.runInNewContext(block.slice(block.indexOf('!function')), { __ns_: ns, document, window, Date, Math, setTimeout: () => 1 }); ns.TamLoUI.init();
  return { ns, body, sent, replies, get: id => document.getElementById(id), packet: packet => ns.TamLoUI.nhan(packet) };
}
const state = extra => ({ act: 'st', local: true, serverNow: Date.now(), lich: { id: 'local:1' }, rules: 'Một người · ba chặng NPC · mở cả ngày.', remaining: 2, duDieuKien: true, ...extra });

test('native TamLo local discovery opens outside public schedule and enters real trial', () => {
  const f = fixture(); f.packet(state()); f.ns.TamLoUI.show();
  assert.match(f.get('tl-info').textContent, /Một người · ba chặng NPC/); assert.equal(f.get('tl-act').textContent, 'Vào thử luyện'); assert.equal(f.get('tl-act').disabled, false); assert.equal(f.get('tamlo').querySelector('.sheet-kicker').textContent, 'MỘT NGƯỜI · BA CHẶNG');
  f.get('tl-act').click(); assert.equal(f.sent.at(-1).act, 'ghiDanh');
  f.packet(state({ duDieuKien: false, remaining: 0, tuCachWhy: 'Đã hết lượt.' })); assert.equal(f.get('tl-act').disabled, true); assert.match(f.get('tl-info').textContent, /Đã hết lượt/);
});

test('native TamLo admission heartbeat enables recall and explicit cancel without fictitious objectives', () => {
  const f = fixture(); f.ns.SceneWorld.map.data.id = 'tam_lo'; f.packet(state({ trongTran: true }));
  f.packet({ act: 'ghep', local: true, doi: 0, ds: [{ id: 'me', ten: 'Người chơi', doi: 0 }], trangThai: 'DANG_DAU' }); f.packet({ act: 'khoi' });
  f.packet({ act: 'nhip', local: true, serverNow: Date.now(), t: 1000, ha: [3, 0], tru: [0, 0], nha: [1, 1], stageName: 'Hạ chín vệ binh', rong: { so: 0, tran: 0, dd: [0, 0] }, baron: { den: [0, 0] } }); f.ns.TamLoUI.update();
  assert.equal(f.get('tl-ve').classList.contains('hidden'), false); assert.equal(f.get('tl-rong').textContent, 'Hạ chín vệ binh'); assert.match(f.get('tl-baron').textContent, /không có Rồng/);
  f.get('tl-ve').click(); assert.equal(f.sent.at(-1).act, 'hoiThanh'); f.packet({ act: 'hoiThanh', bat: Date.now(), den: Date.now() + 8000 }); f.get('tl-ve').click(); assert.equal(f.sent.at(-1).act, 'huyHoiThanh');
  f.packet({ act: 'hoiThanhHuy' }); assert.equal(f.ns.TamLoUI.trangThai().hoiThanh, null);
});

test('native TamLo shop sends displayed batch size and local result reports actual NPC progress', () => {
  const f = fixture(); f.replies.bxh = { ok: true, local: true, me: { diem: 8, tran: 0 }, ds: [] }; f.packet(state()); f.ns.TamLoUI.show('quay');
  const batch = all(f.get('tl-quay')).find(el => el.tagName === 'button' && el.textContent === 'x4'); assert.ok(batch); batch.click(); assert.equal(f.sent.findLast(s => s.act === 'doi').payload.n, 4);
  f.packet({ act: 'ketqua', local: true, ketQua: 'thang', thang: 0, thoi: 200, ha: [13, 0], tru: [3, 0], qua: [{ id: 'diem_tam_lo', n: 10 }] });
  assert.equal(f.get('tl-kq-hang').textContent, 'HOÀN THÀNH THỬ LUYỆN'); assert.match(f.get('tl-kq-top').textContent, /13 đơn vị NPC/); assert.match(f.get('tl-kq-top').textContent, /3 \/ 3 trụ/);
});

test('native TamLo spectator state keeps recall off and leave sends thoiXem', () => {
  const f = fixture(); f.ns.SceneWorld.map.data.id = 'tam_lo'; f.packet(state({ trongTran: true })); f.packet({ act: 'xem', local: true, khoi: true, ds: [{ id: 'actor', ten: 'Người đang thử', doi: 0 }], tenBang: 'NPC', soTran: 1 }); f.ns.TamLoUI.update();
  assert.equal(f.ns.TamLoUI.dangXem(), true); assert.equal(f.get('tl-ve').classList.contains('hidden'), true); f.get('tl-xem-roi').click(); assert.equal(f.sent.at(-1).act, 'thoiXem');
});
