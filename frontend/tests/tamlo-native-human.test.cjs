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
  getContext() { return { clearRect() {} }; }
}
function all(root) { return [root, ...root.children.flatMap(all)]; }
function matches(element, selector) {
  const pieces = selector.split(/\s+/), end = pieces.pop();
  if (pieces.length) { let ancestor = element.parentNode; while (ancestor && !matches(ancestor, pieces.join(' '))) ancestor = ancestor.parentNode; if (!ancestor) return false; }
  const attr = /\[([\w-]+)\]/.exec(end); if (attr && !(attr[1].startsWith('data-') ? attr[1].slice(5) in element.dataset : attr[1] in element)) return false;
  const plain = end.replace(/\[[^\]]+\]/g, ''); return plain.startsWith('#') ? element.id === plain.slice(1) : plain.startsWith('.') ? element.classList.contains(plain.slice(1)) : element.tagName === plain;
}
function fixture() {
  const body = new Element('body'), sent = [], replies = Object.create(null), captions = [];
  const ns = { TamLo: { MAP: 'tam_lo', DOI: [{ ten: 'Xanh' }, { ten: 'Đỏ' }], DIEM_ID: 'diem_tam_lo', DIEM_TEN: 'Điểm Tam Lộ', CHAP_NHAN_MS: 20000, CHIA_DOI_MS: 20000, MAN_CHO_THEM_MS: 5000, DAU_HANG: { MO_SAU: 600000, PHIEU_MS: 30000 }, QUAY_DOI: [], THUONG_THANG: { diem: 10 }, THUONG_THUA: { diem: 5 }, lich: () => ({ id: 'public', giaiDoan: 'CHUA_MO' }), bangCua: () => ({ bang: 'luyen_khi' }), dem: n => String(n), gioDoc: () => '' },
    SceneWorld: { player: { realmId: 'luyen_khi_7', x: 320, y: 320 }, map: { data: { id: 'tan_vien' } } }, HUD: { setCaption: text => captions.push(text) },
    Gateway: { ready: true, selfId: 'me', tamLo(act, payload, callback) { sent.push({ act, payload }); callback?.(replies[act] || { ok: true }); } } };
  const document = { body, createElement: tag => new Element(tag), querySelector: selector => all(body).find(el => matches(el, selector)) || null, querySelectorAll: selector => all(body).filter(el => matches(el, selector)), getElementById: id => all(body).find(el => el.id === id) || null };
  const window = { innerWidth: 1280, innerHeight: 720, addEventListener() {}, localStorage: { getItem() { return null; }, removeItem() {}, setItem() {} } };
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/08_entities_network_and_gateway.js'), 'utf8');
  for (const name of ['// Module #481: TamLoCho', '// Module #482: TamLoUI']) {
    const start = source.indexOf(name), end = source.indexOf('\n} catch (err)', start), block = source.slice(start, end);
    vm.runInNewContext(block.slice(block.indexOf('!function')), { __ns_: ns, document, window, Date, Math, setTimeout: () => 1 });
  }
  ns.TamLoUI.init();
  return { ns, body, sent, replies, captions, get: id => document.getElementById(id), packet: packet => ns.TamLoUI.nhan(packet) };
}
const state = extra => ({ act: 'st', nativeTamLo: true, human: true, local: false, localScheduler: true, serverNow: Date.now(), lich: { id: 'human:1' }, remaining: 2, duDieuKien: true, daGhi: false, trangThai: 'DANG_KY', tenBang: 'Luyện Khí', queue: { count: 0, minimum: 10, gatherMs: 5000, expiresMs: 120000 }, ...extra });
const roster = Array.from({ length: 10 }, (_, i) => ({ id: i ? `player${i}` : 'me', ten: `Tu sĩ ${i + 1}`, doi: i < 5 ? 0 : 1, canh: 'luyen_khi_7', ha: i, chet: 0, tro: 2, song: true }));

test('human native queue is available outside public hours and cancels without entering training', () => {
  const f = fixture(); f.packet(state()); f.ns.TamLoUI.show();
  assert.equal(f.get('tl-act').textContent, 'Ghép trận 5 chọi 5'); assert.equal(f.get('tl-act').disabled, false); assert.equal(f.get('tl-clock').textContent, 'Mở cả ngày');
  assert.match(f.get('tl-info').textContent, /10 người cùng bảng, cùng khu/); assert.equal(f.get('tamlo').querySelector('.sheet-kicker').textContent, '5 CHỌI 5 · BA ĐƯỜNG');
  f.get('tl-act').click(); assert.equal(f.sent.at(-1).act, 'ghiDanh'); assert.equal(f.sent.at(-1).payload, undefined);
  f.packet(state({ daGhi: true, trangThai: 'CHO_GHEP', queue: { count: 7, minimum: 10, gatherMs: 5000, expiresMs: 120000 } }));
  assert.match(f.get('tl-clock').textContent, /7\/10 người/); assert.equal(f.get('tl-act').textContent, 'Huỷ ghép trận'); f.get('tl-act').click(); assert.equal(f.sent.at(-1).act, 'huy');
  f.ns.TamLoUI.hide(); assert.equal(f.get('tl-toast').classList.contains('hidden'), false); assert.equal(f.get('tl-toast-clock').textContent, '7/10'); assert.equal(f.get('tl-toast-act').dataset.act, 'huy');
});

test('human reconnect restores actual confirmation controls, retries rejection, and routes refusal', () => {
  const f = fixture(), den = Date.now() + 20000;
  f.packet(state({ daGhi: true, trangThai: 'CHO_CHAP_NHAN', chapNhan: { den, tong: 10, da: 3, toi: false } })); f.ns.TamLoUI.show();
  assert.equal(f.get('tl-cn').classList.contains('hidden'), false); assert.equal(f.get('tl-act').textContent, 'Chơi luôn!');
  f.replies.chapNhan = { ok: false, why: 'Không lưu được.' }; f.get('tl-cn-ok').click();
  assert.equal(f.sent.at(-1).act, 'chapNhan'); assert.equal(f.get('tl-cn-ok').disabled, false); assert.equal(f.ns.TamLoCho.trangThai().cn.da, 3); assert.equal(f.captions.at(-1), 'Không lưu được.');
  f.replies.chapNhan = { ok: true }; f.get('tl-act').click(); assert.equal(f.get('tl-cn-ok').disabled, true); f.ns.TamLoUI.hide(); assert.equal(f.get('tl-toast-act').disabled, true); assert.match(f.get('tl-toast-act').textContent, /Chờ người chơi khác/);
  f.get('tl-cn-tu').click(); assert.equal(f.sent.at(-1).act, 'tuChoi');
  f.packet(state()); assert.equal(f.get('tl-cn').classList.contains('hidden'), true);
});

test('human match displays ten real players, objectives, recall cancellation and actual results', () => {
  const f = fixture(), now = Date.now(); f.ns.SceneWorld.map.data.id = 'tam_lo';
  f.packet(state({ daGhi: true, trongTran: true, trangThai: 'DANG_DAU' }));
  f.packet({ act: 'man', den: now + 10000, t0: now + 35000, ds: roster, doi: 0, tenBang: 'Luyện Khí', soTran: 1, tai: [] });
  assert.equal(f.get('tl-man-ta').children.length, 5); assert.equal(f.get('tl-man-dich').children.length, 5);
  f.packet({ act: 'ghep', nativeTamLo: true, human: true, doi: 0, ds: roster, trangThai: 'DANG_DAU', t0: now - 1000 }); f.packet({ act: 'khoi' });
  f.packet({ act: 'bang', ds: roster }); f.packet({ act: 'nhip', serverNow: now, t: 1000, ha: [10, 5], tru: [2, 1], nha: [1, .8], rong: { so: 1, tran: 4, song: true, luc: 0, dd: [1, 0] }, baron: { song: false, luc: 60000, den: [0, 0] } }); f.ns.TamLoUI.update();
  assert.equal(f.get('tl-ha0').textContent, '10'); assert.match(f.get('tl-rong').textContent, /Cổ Long · đang sống/); assert.match(f.get('tl-baron').textContent, /Baron/); assert.doesNotMatch(f.get('tl-banner').textContent, /NPC|thử luyện/i);
  f.get('tl-ve').click(); assert.equal(f.sent.at(-1).act, 'hoiThanh'); f.packet({ act: 'hoiThanh', bat: now, den: now + 6000 }); f.get('tl-ve').click(); assert.equal(f.sent.at(-1).act, 'huyHoiThanh');
  f.packet({ act: 'ketqua', ketQua: 'thang', thang: 0, tenBang: 'Luyện Khí', lyDo: 'nha', thoi: 300, ha: [10, 5], tru: [3, 1], qua: [{ id: 'diem_tam_lo', n: 10 }] });
  assert.equal(f.get('tl-kq-hang').textContent, 'THẮNG · Luyện Khí'); assert.match(f.get('tl-kq-top').textContent, /Tu sĩ 10/); assert.doesNotMatch(f.get('tl-kq-top').textContent, /NPC|thử luyện/i);
});

test('human entry exposes explicit training and respects qualification without a public clock gate', () => {
  const f = fixture(); f.packet(state()); f.ns.TamLoUI.show();
  const training = all(f.get('tamlo')).find(el => el.tagName === 'button' && el.textContent === 'Thử luyện một người (NPC)'); assert.ok(training); training.click(); assert.equal(f.sent.at(-1).act, 'ghiDanh'); assert.equal(f.sent.at(-1).payload.training, true);
  f.packet(state({ duDieuKien: false, remaining: 0, tuCachWhy: 'Đã hết lượt hôm nay.' })); assert.equal(f.get('tl-act').disabled, true); assert.equal(training.disabled, true); assert.match(f.get('tl-info').textContent, /Đã hết lượt/);
});
