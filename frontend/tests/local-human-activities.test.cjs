const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

class Element {
  constructor(tag) {
    this.tagName = tag; this.children = []; this.parentNode = null; this.className = '';
    this.style = {}; this.dataset = {}; this._text = ''; this.disabled = false;
    const update = (name, on) => {
      const classes = new Set(this.className.split(/\s+/).filter(Boolean));
      if (on) classes.add(name); else classes.delete(name);
      this.className = [...classes].join(' '); return on;
    };
    this.classList = {
      contains: name => this.className.split(/\s+/).includes(name),
      add: (...names) => names.forEach(name => update(name, true)),
      remove: (...names) => names.forEach(name => update(name, false)),
      toggle: (name, on) => update(name, on ?? !this.classList.contains(name)),
    };
  }
  set textContent(text) { this._text = String(text); this.children = []; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  set innerHTML(html) {
    this.replaceChildren();
    const stack = [this];
    for (const token of String(html).match(/<[^>]+>|[^<]+/g) || []) {
      if (token.startsWith('</')) { stack.pop(); continue; }
      if (!token.startsWith('<')) { stack.at(-1)._text += token; continue; }
      const element = new Element(token.match(/^<([\w-]+)/)[1]);
      for (const [, key, value] of token.matchAll(/([\w-]+)="([^"]*)"/g)) element.setAttribute(key, value);
      stack.at(-1).appendChild(element);
      if (!/\/>$/.test(token) && !/^<(?:input|br|img)\b/.test(token)) stack.push(element);
    }
  }
  appendChild(element) { this.children.push(element); element.parentNode = this; return element; }
  replaceChildren(...elements) { this._text = ''; this.children = []; elements.forEach(element => this.appendChild(element)); }
  setAttribute(key, value) { if (key === 'class') this.className = value; else this[key] = value; }
  addEventListener(name, callback) { this[`on${name}`] = callback; }
  querySelector(selector) { return all(this).find(element => element !== this && selector.split('.').slice(1).every(name => element.classList.contains(name))) || null; }
  contains(element) { return all(this).includes(element); }
  click() { if (!this.disabled) this.onclick?.({ target: this, stopPropagation() {} }); }
  getBoundingClientRect() { return { width: 0, height: 0, left: 0, right: 0, top: 0, bottom: 0 }; }
}
function all(root) { return [root, ...root.children.flatMap(all)]; }
function button(root, pattern) {
  const found = all(root).find(element => element.tagName === 'button' && pattern.test(element.textContent));
  assert.ok(found, `missing ${pattern}: ${root.textContent}`); return found;
}
function source(file) { return fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8'); }
function moduleSource(number) {
  const text = source('09_hud_and_modal_controllers.js');
  const start = text.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1);
  const block = text.slice(start, text.indexOf('\n} catch (err)', start));
  return block.slice(block.indexOf('!function'));
}
function fixture(native, reply) {
  const body = new Element('body'), head = new Element('head'), sent = [];
  const ns = {
    SceneWorld: { player: { x: 320, y: 320 }, map: { data: { id: 'tan_vien' } } },
    TongMonChien: { MAP: 'san_dau_vip', MAP_CHO: 'cho_tmc', LUOT_MOI_TONG: 5, lich: () => ({ id: 'public-old', giaiDoan: 'NGHI' }), thuDoc: () => 'Thứ 3', gioDoc: () => '21:00', ngayKhaiDoc: () => 'Thứ 3/7', tenTran: () => 'Công khai',
      UY_DANH_NHANH: {}, CHIEN_HUAN: {} },
    Gateway: { ready: true, sect: { id: 'guild-a', ten: 'Tông A' },
      cmd(cmd, payload, callback) { sent.push({ cmd, payload }); callback?.(reply); },
      tmc(act, callback) { sent.push({ cmd: `tmc.${act}` }); callback?.(act === 'bang' ? { ok: true, bang: { local: true, tuan: 'cục bộ', ds: [] } } : { ok: true }); },
    },
  };
  const window = { __ns_: ns, innerWidth: 1280, addEventListener() {}, localStorage: { getItem() { return null; }, setItem() {}, removeItem() {} } };
  const context = vm.createContext({ __ns_: ns, window, document: { body, head, readyState: 'complete', createElement: tag => new Element(tag), getElementById: id => all(body).find(element => element.id === id) || null }, Math, Date, setTimeout: () => 1, setInterval: () => 1 });
  vm.runInContext(native ? moduleSource(484) : source('11_local_activities.js'), context);
  if (native) ns.TongMonChienUI.init();
  return { ns, body, sent };
}
function localState(extra = {}) {
  const now = Date.now();
  return { local: true, lich: { id: 'local-match', bayGio: now, giaiDoan: 'DANG_KY', batDauLuc: now, ketThucLuc: now + 120000 }, duocGhiDanh: true, duocHuy: true,
    toi: { duTuCach: 3, daGhiDanh: false, daDung: 0 }, ...extra };
}

test('native TMC uses the local server schedule and renders manual three-phase rules', () => {
  const f = fixture(true), state = localState();
  f.ns.TongMonChienUI.apply(state);
  assert.equal(f.ns.TongMonChienUI.currentSchedule(Date.now()).id, 'local-match');
  f.ns.TongMonChienUI.show();
  assert.match(f.body.textContent, /Ghép hai tông người thật · mở cả ngày/);
  assert.match(f.body.textContent, /Tông Chủ, hoặc Trưởng Lão khi chủ offline/);
  assert.match(f.body.textContent, /90 giây và nghỉ 20 giây/);
  assert.match(f.body.textContent, /10\.000 Linh Thạch/);
  assert.doesNotMatch(f.body.textContent, /Tự vào lúc|5 lượt|Nhánh loại trực tiếp|Tuần cục bộ|Cấm trận pháp/);
  button(f.body, /^Ghép hai tông$/).click();
  assert.equal(f.sent.at(-1).cmd, 'tmc.ghiDanh');
});

test('native TMC lets a queued ordinary member leave without advertising guild cancellation', () => {
  const f = fixture(true), state = localState({ duocGhiDanh: false, duocHuy: false, toi: { daGhiDanh: true, duTuCach: 3, trongCho: true } });
  const model = f.ns.TongMonChienUI.toastModel(state.lich, state, f.ns.Gateway.sect, Date.now(), 'tan_vien', null);
  assert.equal(model.act, 'roi'); assert.equal(model.btn, 'Rời hàng ghép');
  f.ns.TongMonChienUI.apply(state); f.ns.TongMonChienUI.show();
  button(f.body, /^Rời hàng ghép$/).click();
  assert.equal(f.sent.at(-1).cmd, 'tmc.roi');
});

test('local activity catalog distinguishes guild match and raid capacities without null ranges', () => {
  const f = fixture(false, { ok: true, activity: { active: false }, activities: [
    { id: 'tmc', name: 'Tông Môn Chiến', minutes: 8, used: 0, daily: 1, human: true, guildTeams: true, minimumGuild: 3, maximumGuild: 10 },
    { id: 'huthien', name: 'Sỹ Sách Điện', minutes: 30, used: 0, daily: 1, human: true, raid: true, minimum: 6, maximum: null, minimumGuild: 3, maximumGuild: 20 },
  ] });
  f.ns.LocalActivityUI.open();
  assert.match(f.body.textContent, /2 tông · 3–10 người thật\/tông/);
  assert.match(f.body.textContent, /3–20 người\/tông · nhiều tông tranh điện/);
  assert.doesNotMatch(f.body.textContent, /null|6–0|Sỹ Sách Điện.*Vào thử luyện/);
  button(f.body, /^Ghép hai tông$/).click();
  assert.equal(f.sent.at(-1).cmd, 'activity.vao'); assert.equal(f.sent.at(-1).payload.kind, 'tmc');
});

test('local TMC queue and match results show two real guilds and own withdrawal', () => {
  const f = fixture(false, { ok: true, activities: [], activity: { active: true, id: 'match', kind: 'tmc', name: 'Tông Môn Chiến', guildTeams: true, phase: 'queue', queue: { minimumGuild: 3, maximumGuild: 10, gatherMs: 5000 } } });
  f.ns.LocalActivityUI.open();
  assert.match(f.body.textContent, /hai tông khác nhau cùng khu/);
  assert.doesNotMatch(f.body.textContent, /cùng nhóm cảnh giới|2–16/);
  button(f.body, /^Rời hàng ghép$/).click();
  assert.equal(f.sent.at(-1).cmd, 'activity.roi');
  f.ns.LocalActivityUI.receive({ activity: { active: true, kind: 'tmc', name: 'Tông Môn Chiến', guildTeams: true, phase: 'rest', spectator: true, end: Date.now() + 60000, teams: [{ name: 'Tông A' }, { name: 'Tông B' }], scores: [1, 0], results: ['a'], stageName: 'Nghỉ giữa hiệp' } });
  assert.match(f.body.textContent, /Tông A · 1 điểm — Tông B · 0 điểm/);
  assert.match(f.body.textContent, /Hiệp 1: Tông A/);
  assert.match(f.body.textContent, /không được đánh hay hỗ trợ/);
});

test('Lam Lang trial displays shared fate and sends real vow choices before boss lock', () => {
  const activity = { active: true, id: 'lam-lang-trial', kind: 'lamlang', name: 'Lãm Làng',
    stage: 1, stageName: 'Cứu phàm dân', end: Date.now() + 60000, lives: 3, menh: 72.5, oath: 'xuan' };
  const f = fixture(false, { ok: true, activities: [], activity });
  f.ns.LocalActivityUI.open();
  assert.match(f.body.textContent, /Tông Mệnh: 72\.5%/);
  assert.match(f.body.textContent, /Hồi Xuân ✓/);
  button(f.body, /^Hộ Mệnh/).click();
  assert.equal(f.sent.at(-1).cmd, 'lamlang.the');
  assert.equal(f.sent.at(-1).payload.id, 'menh');
  f.ns.LocalActivityUI.receive({ activity: { ...activity, stage: 3, stageName: 'Quyết chiến Tà Soái' } });
  for (const label of [/^Liệt Kiếm/, /^Hồi Xuân/, /^Hộ Mệnh/]) assert.equal(button(f.body, label).disabled, true);
});

test('native Lam Lang discovery renders actual local trial rules and routes current progress', () => {
  const dialogs = [], sent = [];
  let opened = 0;
  const local = { local: true, coTong: true, duCanhGioi: true, daDuHomNay: false,
    rules: 'Thử luyện cục bộ · không phát buff tông hoặc Cống Hiến.' };
  const ns = { LamLang: { MAP: 'lam_lang', CHIEN_HUAN: 'chien_huan' }, Inventory: { count: () => 3 },
    HUD: { openDialog: (...args) => dialogs.push(args), closeDialog() {}, setCaption() {} },
    LocalActivityUI: { open: () => opened++ },
    Gateway: { ready: true, cmd(command, payload, callback) { sent.push({ command, payload }); callback?.({ ok: true, ll: local }); } } };
  vm.runInNewContext(moduleSource(534), { __ns_: ns, Date, Math, setInterval: () => 1, setTimeout: () => 1 });
  ns.LamLangUI.ngoai = local;
  ns.LamLangUI.moBang();
  assert.match(dialogs.at(-1)[1], /không phát buff tông/);
  assert.doesNotMatch(dialogs.at(-1)[1], /01:00|24 giờ|Cống Hiến mỗi người/);
  dialogs.at(-1)[2].choices[0].onChoose();
  assert.equal(sent.at(-1).command, 'lamlang.mo');
  ns.LamLangUI.ngoai = { ...local, run: { laThanhVien: true } };
  ns.LamLangUI.moBang();
  dialogs.at(-1)[2].choices[0].onChoose();
  assert.equal(opened, 1);
});
