const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

class Element {
  constructor(tag) {
    this.tagName = tag; this.nodeType = 1; this.children = []; this.className = '';
    this.dataset = {}; this.attributes = {}; this.style = {}; this._text = ''; this.disabled = false;
    const set = (name, on) => { const names = new Set(this.className.split(/\s+/).filter(Boolean));
      on ? names.add(name) : names.delete(name); this.className = [...names].join(' '); return on; };
    this.classList = { contains: name => this.className.split(/\s+/).includes(name),
      add: (...names) => names.forEach(name => set(name, true)),
      remove: (...names) => names.forEach(name => set(name, false)),
      toggle: (name, on) => set(name, on ?? !this.classList.contains(name)) };
  }
  appendChild(child) { child.parentNode = this; this.children.push(child); return child; }
  get childNodes() { return this.children; }
  get firstChild() { return this.children[0] || null; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  set textContent(value) { this._text = String(value); this.children = []; }
  set innerHTML(value) {
    this.replaceChildren(); const stack = [this];
    for (const token of String(value).match(/<[^>]+>|[^<]+/g) || []) {
      if (token.startsWith('</')) { stack.pop(); continue; }
      if (!token.startsWith('<')) { stack.at(-1)._text += token; continue; }
      const child = new Element(token.match(/^<([\w-]+)/)[1]);
      for (const [, key, text] of token.matchAll(/([\w-]+)="([^"]*)"/g)) child.setAttribute(key, text);
      stack.at(-1).appendChild(child);
      if (!/\/>$/.test(token) && !/^<(input|img|br)\b/.test(token)) stack.push(child);
    }
  }
  replaceChildren(...children) { this.children = []; this._text = ''; children.forEach(child => this.appendChild(child)); }
  setAttribute(key, value) {
    this.attributes[key] = String(value);
    if (key === 'class') this.className = String(value);
    else if (key.startsWith('data-')) this.dataset[key.slice(5)] = String(value);
    else this[key] = value;
  }
  getAttribute(key) { return this.attributes[key] ?? null; }
  addEventListener(event, callback) { this[`on${event}`] = callback; }
  querySelectorAll(selector) { return all(this).filter(child => child !== this && matches(child, selector)); }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  contains(element) { return all(this).includes(element); }
  click() { if (!this.disabled) this.onclick?.({ target: this, stopPropagation() {} }); }
  getBoundingClientRect() { return { width: 0, height: 0, top: 0, bottom: 0, left: 0, right: 0 }; }
}
function all(root) { return [root, ...root.children.flatMap(all)]; }
function matches(element, selector) {
  const parts = selector.split(/\s+/), end = parts.pop();
  if (parts.length) { let parent = element.parentNode;
    while (parent && !matches(parent, parts.join(' '))) parent = parent.parentNode;
    if (!parent) return false;
  }
  return end.startsWith('#') ? element.id === end.slice(1)
    : end.startsWith('.') ? end.slice(1).split('.').every(name => element.classList.contains(name))
      : element.tagName === end;
}
function button(root, pattern) {
  const found = all(root).find(element => element.tagName === 'button' && pattern.test(element.textContent));
  assert.ok(found, `missing ${pattern}: ${root.textContent}`); return found;
}
function source(file) { return fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8'); }
function moduleSource(file, number) {
  const text = source(file), start = text.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1);
  const block = text.slice(start, text.indexOf('\n} catch (err)', start));
  return block.slice(block.indexOf('!function'));
}
function fixture(storage = new Map()) {
  let clock = Date.parse('2026-12-01T13:05:00Z');
  class ClockDate extends Date {
    constructor(...args) { super(...(args.length ? args : [clock])); }
    static now() { return clock; }
  }
  const body = new Element('body'), head = new Element('head'), sent = [], replies = {}, captions = [], sounds = [];
  const ns = { Auth: { user: { id: 'account-a' } }, ITEMS: { chien_huan: { name: 'Chiến Huân' } },
    SceneWorld: { player: { downed: false, x: 320, y: 320 }, map: { data: { id: 'tan_vien' } } },
    HUD: { setCaption: text => captions.push(text) }, Audio: { play: name => sounds.push(name) },
    Gateway: { ready: true, socket: {}, selfId: 'me', remotes: {}, cmd(command, payload, callback) {
      sent.push({ command, payload }); callback?.(replies[command] ?? { ok: true });
    } } };
  const document = { body, head, readyState: 'complete', createElement: tag => new Element(tag),
    getElementById: id => all(body).find(element => element.id === id) || null };
  const window = { __ns_: ns, innerWidth: 1280, sessionStorage: {
    getItem: key => storage.get(key) ?? null, setItem: (key, value) => storage.set(key, value) } };
  const context = vm.createContext({ __ns_: ns, window, document, Math, Date: ClockDate,
    setTimeout: () => 1, setInterval: () => 1 });
  vm.runInContext(moduleSource('03_cultivation_and_game_systems.js', 52), context);
  vm.runInContext(moduleSource('09_hud_and_modal_controllers.js', 485), context);
  ns.LinhThuUI.init();
  return { ns, body, sent, replies, captions, sounds, storage,
    get: id => document.getElementById(id), now: () => clock,
    setTime(value) { clock = value; }, advance(ms = 250) { clock += ms; },
    packet: packet => ns.LinhThuUI.nhan(packet),
    update() { clock += 250; ns.LinhThuUI.update(); },
    tab() { const root = body.appendChild(new Element('section')); ns.LinhThuUI.veTab(root); return root; },
    loadTraining() { vm.runInContext(source('11_local_activities.js'), context); },
  };
}
const state = (f, extra = {}) => ({ op: 'linhthu', act: 'st', nativeLinhThu: true, local: false,
  serverNow: f.now(), lich: f.ns.LinhThu.lich(f.now()), tong: { id: 'guild-a', ten: 'Thanh Vân' },
  daGhi: false, daKhoa: false, tuCach: null, soTongMinh: 3, trangThai: '', ...extra });
const roster = [
  { id: 'me', ten: 'Đạo hữu', doi: 0 }, { id: 'ally', ten: 'Đồng môn', doi: 0 },
  { id: 'enemy', ten: 'Đối thủ', doi: 1 }, { id: 'ltc:offline', ten: 'Đồng môn vắng', doi: 1, pt: true },
];
const match = (f, extra = {}) => ({ op: 'linhthu', act: 'ghep', nativeLinhThu: true,
  serverNow: f.now(), id: 'native-tree-1', doi: 0,
  ben: [{ id: 'guild-a', ten: 'Thanh Vân', diem: 100, so: 3 }, { id: 'guild-b', ten: 'Huyền Sơn', diem: 145, so: 3 }],
  ds: roster, t0: f.now() - 1000, het: f.now() + 899000, trangThai: 'DANG_DAU', ...extra });
const pulse = (f, extra = {}) => ({ op: 'linhthu', act: 'nhip', nativeLinhThu: true,
  serverNow: f.now(), tt: 'DANG_DAU', t0: f.now() - 1000, het: f.now() + 899000,
  diem: [100, 145], cay: { chu: 0, tranh: false, n: [3, 0], toc: 1 },
  an: { chin: true, doi: 0, phien: [0, 0, 0], ms: 2500 }, can: [[[1, 0], [1, 0], [0, 0]], [[1, 0], [1, 0], [1, 0]]],
  ab: [0.12, 0], hsNhanh: [true, false], tam: { co: true, xong: -1, ms: [4000, 0], ai: ['Đạo hữu', ''], den: f.now() },
  bay: { song: f.now() + 30000, hoi: f.now() + 90000, con: [true, false, true, true] },
  vu: [[f.now() + 20000, 0, 0, 0, ''], [0, 0, 0, 0, '']], bia: [[1, 0, 0], [0, 0, 0]], chonBia: 1, ...extra });
const result = (f, extra = {}) => ({ op: 'linhthu', act: 'ketqua', nativeLinhThu: true,
  serverNow: f.now(), runId: 'native-tree-1', resultId: 'native-tree-1:result', ketQua: 'thang', doi: 0,
  bac: 'du', dg: 45, lyDo: 'du_diem', qua: [{ id: 'linh_thach', n: 1500 }, { id: 'chien_huan', n: 10 }],
  tomTat: { ben: [{ ten: 'Thanh Vân', diem: 600 }, { ten: 'Huyền Sơn', diem: 420 }], thoi: 550,
    mvp: { ten: 'Đạo hữu', dg: 45 }, quy: [10000, 0] }, ve: 45000, ...extra });

test('the recovered native calendar preserves Vietnam registration, prep, battle and exit deadlines', () => {
  const f = fixture(), rules = f.ns.LinhThu;
  assert.equal(rules.moTaLich(), 'Thứ Ba 20:00 · Thứ Bảy 20:00');
  const registration = Date.parse('2026-12-01T13:00:00Z'), locked = registration + 16 * 60000;
  const calendar = rules.lich(registration);
  assert.equal(calendar.moDangKyLuc, registration); assert.equal(calendar.khoaLuc, locked);
  assert.equal(calendar.khoiLuc, locked + 30000); assert.equal(calendar.ketThucLuc, locked + 30000 + 900000);
  for (const [time, phase] of [[registration - 1, 'CHUA_MO'], [registration, 'DANG_KY'],
    [locked - 1, 'DANG_KY'], [locked, 'CHUAN_BI'], [locked + 30000, 'DANG_DAU'],
    [locked + 930000, 'KET']]) assert.equal(rules.lich(time).giaiDoan, phase);
  assert.equal(rules.NAN_LAI_MS, 45000);
  assert.equal(rules.gioDoc(rules.lich(Date.parse('2026-12-05T13:00:00Z')).khoaLuc), '20:16');
});

test('actual native tab consumes read replies and routes scheduled register and cancel commands', () => {
  const f = fixture(); f.replies['linhthu.xem'] = { ok: true, st: state(f) };
  const root = f.tab();
  assert.equal(f.sent[0].command, 'linhthu.xem'); assert.equal(f.ns.LinhThuUI.st.nativeLinhThu, true);
  assert.match(root.textContent, /Thứ Ba 20:00 · Thứ Bảy 20:00 · khoá 20:16 · 15 phút/);
  button(root, /^Ghi danh$/).click();
  assert.equal(f.sent.at(-1).command, 'linhthu.ghiDanh');
  assert.deepEqual(JSON.parse(JSON.stringify(f.sent.at(-1).payload)), {});
  f.packet(state(f, { daGhi: true, trangThai: 'GHI_DANH' })); button(root, /^Rút tên$/).click();
  assert.equal(f.sent.at(-1).command, 'linhthu.huy');
  f.packet(state(f, { tuCach: 'chua_du_tuoi' }));
  assert.match(root.textContent, /Vào tông chưa đủ 3 giờ/);
  assert.ok(!all(root).some(element => element.tagName === 'button' && element.textContent === 'Ghi danh'));
  f.setTime(Date.parse('2026-12-01T13:16:00Z')); f.packet(state(f, { daGhi: true, daKhoa: true }));
  assert.ok(!all(root).some(element => element.tagName === 'button' && /^(Ghi danh|Rút tên)$/.test(element.textContent)));
  assert.ok(f.sent.every(packet => !packet.payload.training), 'native admission never selects training');
});

test('native read resume and repeated match packets preserve live HUD, real rosters and countdown', () => {
  const f = fixture(); f.ns.SceneWorld.map.data.id = 'linh_thu';
  const readyAt = f.now() + 30000;
  f.replies['linhthu.xem'] = { ok: true, st: state(f, { daGhi: true,
    tran: match(f, { t0: readyAt, trangThai: 'CHUAN_BI' }) }) };
  f.tab(); assert.equal(f.ns.LinhThuUI.tran.id, 'native-tree-1');
  f.packet(pulse(f, { tt: 'CHUAN_BI', t0: readyAt }));
  f.packet({ act: 'bang', ds: roster.map((member, index) => ({ ...member, than: member.pt ? 'offline' : null,
    ha: index, chet: 0, tro: 2, dg: index * 10, song: true })) });
  const joinSounds = f.sounds.length, pulseBefore = f.ns.LinhThuUI.nhip;
  f.packet(match(f, { t0: readyAt, trangThai: 'CHUAN_BI' }));
  assert.equal(f.ns.LinhThuUI.nhip, pulseBefore); assert.equal(f.ns.LinhThuUI.bang.length, 4);
  assert.equal(f.sounds.length, joinSounds, 'same match resume does not repeat the join animation');
  assert.equal(f.ns.LinhThuUI.laDichNguoi({ id: 'enemy' }), false);
  f.setTime(readyAt - 2500); f.ns.LinhThuUI.update(); assert.match(f.get('lt-khai').textContent, /3/);
  f.setTime(readyAt); f.packet({ act: 'khoi' }); f.update();
  assert.equal(f.ns.LinhThuUI.laDichNguoi({ id: 'enemy' }), true);
  assert.equal(f.ns.LinhThuUI.laDichNguoi({ id: 'offline' }), true);
  assert.equal(f.ns.LinhThuUI.laDichNguoi({ id: 'ally' }), false);
  assert.equal(f.ns.LinhThuUI.laDichNguoi({ id: 'enemy', downed: true }), false);
  f.get('lt-hud').click(); assert.match(f.get('lt-bang').textContent, /Đồng môn vắng \(phân thân\)/);
  assert.match(f.get('lt-bang').textContent, /Thanh Vân/); assert.match(f.get('lt-bang').textContent, /Huyền Sơn/);
  assert.equal(f.get('lt-hud').querySelectorAll('.lt-diem')[0].textContent, '100');
});

test('native objective snapshots and every objective event render their authoritative effects', () => {
  const f = fixture(); f.ns.SceneWorld.map.data.id = 'linh_thu';
  f.packet(match(f)); f.packet(pulse(f)); f.update();
  const hud = f.get('lt-hud');
  for (const text of ['giữ (3)', '2.5/5s', '4.0/8s', 'Lôi Phù', '3/4', 'Thủy Vụ tây', 'Bia Tiền Đồn mở', '12%'])
    assert.ok(hud.textContent.includes(text), `${text}: ${hud.textContent}`);
  for (const [packet, expected] of [
    [{ act: 'cay', tranh: true }, /Tranh chấp/],
    [{ act: 'an', k: 'chin' }, /Linh Quả đã chín/],
    [{ act: 'an', k: 'qua', d: 0, ten: 'Thanh Vân', khienMs: 15000 }, /Hộ thuẫn 20%.*15 giây/],
    [{ act: 'can', k: 'cat', d: 0, tuyen: 'thuong', con: 2 }, /Linh Căn Thượng lộ bị cắt/],
    [{ act: 'tam', k: 'hien', diem: 50 }, /Thụ Tâm đã kết/],
    [{ act: 'tam', k: 'xong', d: 1, ten: 'Huyền Sơn', ai: 'Đối thủ', diem: 50 }, /Đối thủ.*\+50 điểm/],
    [{ act: 'bay', k: 'bay', ten: 'Đạo hữu' }, /bẫy hạ lộ sống 45 giây/],
    [{ act: 'bay', k: 'no', ids: ['me'], x: 500, y: 500, d: 1 }, /Sập bẫy Lôi Phù.*Trói 2 giây/],
    [{ act: 'vu', k: 'phu', i: 0, d: 1 }, /Thủy Vụ phủ thượng lộ tây/],
    [{ act: 'bia', k: 'pha', d: 0 }, /Bia Tiền Đồn bị phá.*60 giây/],
  ]) { f.packet(packet); f.update(); assert.match(f.get('lt-giua-man').textContent, expected); }
  f.packet({ act: 'an', k: 'dut', ten: 'Đạo hữu', d: 0 });
  f.packet({ act: 'tam', k: 'dut', ten: 'Đối thủ', d: 1 });
  assert.match(f.get('lt-tin').textContent, /Đạo hữu trúng đòn — đứt niệm/);
  assert.match(f.get('lt-tin').textContent, /Đối thủ trúng đòn — đứt niệm Thụ Tâm/);
});

test('forward-spawn command only changes a boolean preference and automatic revival clears its countdown', () => {
  const f = fixture(); f.ns.SceneWorld.map.data.id = 'linh_thu';
  f.packet(match(f)); f.packet(pulse(f)); f.update();
  const toggle = f.body.querySelector('.lt-bia-nut'); assert.equal(toggle.classList.contains('hidden'), false);
  f.replies['linhthu.hoiSinh'] = { ok: false, why: 'Chưa xác nhận lưu trữ.' }; toggle.click();
  assert.equal(f.sent.at(-1).payload.bia, false); assert.equal(f.ns.LinhThuUI.nhip.chonBia, 1);
  assert.equal(f.captions.at(-1), 'Chưa xác nhận lưu trữ.');
  f.replies['linhthu.hoiSinh'] = { ok: true, bia: false }; toggle.click();
  assert.equal(f.ns.LinhThuUI.nhip.chonBia, 0); assert.match(toggle.textContent, /Hồi sinh ở nhà/);
  f.replies['linhthu.hoiSinh'] = { ok: true, bia: true }; toggle.click();
  assert.equal(f.sent.at(-1).payload.bia, true); assert.equal(f.ns.LinhThuUI.nhip.chonBia, 1);
  f.ns.SceneWorld.player.downed = true; f.packet({ act: 'guc', den: f.now() + 3000 }); f.update();
  assert.equal(toggle.classList.contains('hidden'), true); assert.match(f.get('lt-giua-man').textContent, /Hồi sinh sau 3/);
  const commands = f.sent.length; f.advance(3000); f.ns.SceneWorld.player.downed = false;
  f.packet({ act: 'hoiSinh', bia: true }); f.update();
  assert.equal(f.ns.LinhThuUI.guc, null); assert.equal(f.sent.length, commands, 'revival is a server event, not another command');
  assert.match(f.get('lt-giua-man').textContent, /Hồi sinh ở Bia Tiền Đồn/);
});

test('native result is shown once across replay and reload while failed return remains retryable', () => {
  const f = fixture(); f.ns.SceneWorld.map.data.id = 'linh_thu'; f.packet(match(f));
  f.packet(result(f)); const root = f.get('lt-ket');
  for (const text of ['THẮNG', '600', '420', 'Đạo hữu', '45', 'Linh Thạch ×1500', 'Chiến Huân ×10', '45 giây'])
    assert.ok(root.textContent.includes(text), text);
  const wins = f.sounds.filter(sound => sound === 'pvp_win').length;
  f.replies['linhthu.roi'] = { ok: false, why: 'Đang lưu kết quả.' }; button(root, /^Về làng$/).click();
  assert.equal(root.classList.contains('hidden'), false); assert.equal(f.captions.at(-1), 'Đang lưu kết quả.');
  f.replies['linhthu.roi'] = { ok: true }; button(root, /^Về làng$/).click();
  assert.equal(root.classList.contains('hidden'), true); assert.equal(f.sent.at(-1).command, 'linhthu.roi');
  f.ns.Gateway.socket = {}; f.packet(result(f));
  assert.equal(root.classList.contains('hidden'), true); assert.equal(f.sounds.filter(sound => sound === 'pvp_win').length, wins);
  const reloaded = fixture(f.storage); reloaded.packet(result(reloaded));
  assert.equal(reloaded.get('lt-ket').classList.contains('hidden'), true);
  reloaded.packet(result(reloaded, { runId: 'native-tree-2', resultId: 'native-tree-2:result' }));
  assert.equal(reloaded.get('lt-ket').classList.contains('hidden'), false);
});

test('the generic single-player Linh Thu button explicitly selects training and native catalog does not', () => {
  for (const human of [false, true]) {
    const f = fixture(); f.replies['activity.xem'] = { ok: true, activities: [
      { id: 'linhthu', name: 'Linh Thụ', minutes: 15, used: 0, daily: 1, human, minimum: 3, maximum: 30 },
    ] };
    f.loadTraining(); f.ns.LocalActivityUI.open();
    button(f.body, human ? /^Vào hoạt động$/ : /^Vào thử luyện$/).click();
    assert.equal(f.sent.at(-1).command, 'activity.vao'); assert.equal(f.sent.at(-1).payload.kind, 'linhthu');
    assert.equal(f.sent.at(-1).payload.training, human ? undefined : true);
  }
});
