const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function moduleSource(file, number) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8');
  const start = source.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1);
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  return block.slice(block.indexOf('!function'));
}

class Element {
  constructor(tag) {
    this.tagName = tag;
    this.children = [];
    this.parentNode = null;
    this.className = '';
    this.style = {};
    this.disabled = false;
    this._text = '';
    const update = (name, enabled) => {
      const names = new Set(this.className.split(/\s+/).filter(Boolean));
      if (enabled) names.add(name); else names.delete(name);
      this.className = [...names].join(' ');
      return enabled;
    };
    this.classList = {
      contains: name => this.className.split(/\s+/).includes(name),
      add: (...names) => names.forEach(name => update(name, true)),
      remove: (...names) => names.forEach(name => update(name, false)),
      toggle: (name, enabled) => update(name, enabled ?? !this.classList.contains(name)),
    };
  }
  get isConnected() { return this.tagName === 'body' || !!this.parentNode?.isConnected; }
  set textContent(text) { this._text = String(text); this.children.forEach(child => { child.parentNode = null; }); this.children = []; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  set innerHTML(value) { assert.equal(value, ''); this.textContent = ''; }
  appendChild(child) { child.remove(); this.children.push(child); child.parentNode = this; return child; }
  removeChild(child) { this.children = this.children.filter(value => value !== child); child.parentNode = null; }
  remove() { this.parentNode?.removeChild(this); }
  setAttribute(name, value) { this[name] = value; }
  addEventListener(name, callback) { this[`on${name}`] = callback; }
  click() { if (!this.disabled) this.onclick?.({ target: this, currentTarget: this, stopPropagation() {} }); }
  querySelectorAll(selector) { return descendants(this).filter(child => child !== this && child.classList.contains(selector.slice(1))); }
  getBoundingClientRect() { return { height: 0, bottom: 0 }; }
}

function descendants(root) { return [root, ...root.children.flatMap(descendants)]; }

function fixture() {
  const sent = [], dialogs = [], body = new Element('body');
  const ns = {
    MapData: {},
    Gateway: { ready: true, remotes: {}, cmd(cmd, payload, callback) { sent.push({ cmd, payload }); callback?.({ ok: true }); } },
    HUD: { setCaption() {}, openDialog(title, text, options) { dialogs.push({ title, text, options }); } },
    SceneWorld: { player: { x: 1168, y: 1104 } },
  };
  const context = vm.createContext({
    __ns_: ns, Math, Date, Uint8Array,
    window: { innerWidth: 1280, innerHeight: 720 },
    localStorage: { getItem() { return null; }, setItem() {} },
    document: { body, createElement: tag => new Element(tag), createTextNode(text) { const node = new Element('#text'); node.textContent = text; return node; }, getElementById() { return null; } },
    setInterval: () => 1, clearInterval() {}, setTimeout: () => 1,
  });
  vm.runInContext(moduleSource('05_world_maps_and_environment_art.js', 121), context);
  vm.runInContext(moduleSource('05_world_maps_and_environment_art.js', 122), context);
  ns.SceneWorld.map = { data: ns.MapData.TAM_MA };
  vm.runInContext(moduleSource('09_hud_and_modal_controllers.js', 535), context);
  return { ns, sent, dialogs, body, elements: name => descendants(body).filter(el => el.classList.contains(name)) };
}

function state(gd, song = true) {
  return { k: 'st', serverNow: Date.now(), gd, catCau: -1,
    cai: { soMa: 0, banGiay: 60, nangCao: false, vaiPhu: 'tat', khuyen: false },
    ten: { 0: 'Đỏ', 1: 'Xanh', 2: 'Vàng' }, so: 5, chu: true, cho: [],
    toi: { mat: 0, vai: 'de_tu', song, viec: [] },
    hop: { loai: 'chuong', boi: 1, pha: 'ban', het: Date.now() + 60000, phieuCuaToi: null,
      ds: [{ mat: 0, song }, { mat: 1, song: true }, { mat: 2, song: false }], noi: [] },
  };
}

test('Tâm Ma discussion cannot cast a vote; voting and results follow the server phase', () => {
  const f = fixture(), current = state('hop');
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('tmk-hop-the').length, 3);
  assert.ok(f.elements('tmk-hop-the').every(button => button.disabled));
  const skip = f.elements('tmk-hop-chan')[0].children[0];
  assert.equal(skip.disabled, true);
  skip.click(); f.elements('tmk-hop-the')[1].click();
  assert.equal(f.sent.length, 0);

  current.hop.pha = 'phieu';
  f.ns.TamMaUI.onGoi(current);
  assert.deepEqual(f.elements('tmk-hop-the').map(button => button.disabled), [false, false, true]);
  f.elements('tmk-hop-the')[1].click();
  assert.equal(f.sent.length, 0);
  f.elements('tmk-hop-the')[1].click();
  assert.equal(f.sent[0].cmd, 'tamma.phieu');
  assert.equal(f.sent[0].payload.mat, 1);
  skip.click();
  assert.equal(f.sent[1].payload.mat, -1);

  current.hop.pha = 'ket';
  current.hop.ketQua = { an: -1, bo: 1, phieu: {} };
  f.ns.TamMaUI.onGoi(current);
  assert.ok(f.elements('tmk-hop-the').every(button => button.disabled));
  assert.equal(skip.disabled, true);
  assert.equal(skip.style.display, 'none');
  assert.match(f.elements('tmk-hop-kq')[0].textContent, /Không ai bị phong ấn/);
});

test('Tâm Ma ghost only observes votes and accepted leave clears the activity UI', () => {
  const f = fixture(), current = state('hop', false);
  current.hop.pha = 'phieu';
  f.ns.TamMaUI.onGoi(current);
  assert.ok(f.elements('tmk-hop-the').every(button => button.disabled));
  assert.equal(f.elements('tmk-hop-chan')[0].children[0].disabled, true);
  assert.match(f.elements('tmk-hop-kq')[0].textContent, /Du Hồn chỉ xem/);
  f.ns.TamMaUI.onGoi({ k: 'roi' });
  assert.equal(f.ns.TamMaUI.st, null);
  assert.equal(f.elements('tmk-modal').length, 0);
  assert.equal(f.body.classList.contains('tmk-trong'), false);
});

test('Tâm Ma basic lobby exposes supported settings and remains open every day', () => {
  const f = fixture();
  f.ns.TamMaUI.onGoi(state('cho'));
  const rows = f.elements('tmk-cai-hang');
  assert.equal(rows.length, 2);
  assert.match(rows[0].textContent, /Số Ma/);
  assert.match(rows[1].textContent, /Bàn bạc/);
  rows[1].children.find(button => button.textContent === '90s').click();
  assert.equal(f.sent[0].cmd, 'tamma.caiDat');
  assert.equal(f.sent[0].payload.banGiay, 90);
  assert.equal(f.ns.TamMa.CAI_MAC_DINH.vaiPhu, 'tat');
  assert.equal(f.ns.TamMa.CAI_MAC_DINH.huong, false);
  assert.equal(f.ns.TamMa.CAI_MAC_DINH.khuyen, false);
  for (let day = 0; day < 7; day++) {
    const date = Date.parse('2026-11-23T00:00:00+07:00') + day * 86400000;
    assert.equal(f.ns.TamMa.moHomNay(date), true);
    for (const hour of [0, 12, 23]) assert.equal(f.ns.TamMa.ghepMo(date + hour * 3600000), true);
  }
  assert.match(f.ns.TamMa.LICH_MO, /hằng ngày/);
});

test('Tâm Ma capability lobby exposes working secondary-role settings and labels unsupported options', () => {
  const f = fixture(), current = state('cho');
  current.cai.loVai = true;
  current.caiHoTro = ['soMa', 'banGiay', 'vaiPhu', 'loVai'];
  f.ns.TamMaUI.onGoi(current);
  const rows = f.elements('tmk-cai-hang');
  assert.equal(rows.length, 6);
  for (const row of rows.slice(0, 4)) assert.ok(row.children.slice(1).every(button => !button.disabled));
  for (const row of rows.slice(4)) {
    assert.match(row.textContent, /chưa hỗ trợ/);
    assert.ok(row.children.slice(1).every(button => button.disabled));
    row.children[1].click();
  }
  assert.equal(f.sent.length, 0);
  rows[2].children.find(button => button.textContent === 'Luôn').click();
  rows[3].children.find(button => button.textContent === 'Không').click();
  assert.deepEqual(f.sent.map(item => [item.cmd, JSON.stringify(item.payload)]), [
    ['tamma.caiDat', '{"vaiPhu":"luon"}'], ['tamma.caiDat', '{"loVai":false}'],
  ]);
  assert.match(f.elements('tmk-cai-ghi')[0].textContent, /Bật Nâng cao để dùng Huyễn Hình.*Thủy Kính/);
  assert.match(f.elements('tmk-cai-ghi')[0].textContent, /Xong Tông Vụ chọn một Linh Phù/);
  f.ns.TamMaUI.moLuat();
  assert.match(f.dialogs.at(-1).text, /VAI PHỤ.*Hộ Pháp.*Vấn Hồn Sư.*Chưởng Đăng/);
  assert.match(f.dialogs.at(-1).text, /LINH PHÙ.*một lá mỗi ván.*80 đơn vị.*30 giây/);
  assert.match(f.dialogs.at(-1).text, /hai Tông Vụ giả.*20 giây.*40 giây/);
  assert.match(f.dialogs.at(-1).text, /mỗi ván có một Tẩu Hỏa Đệ Tử.*bị giết không thắng.*Linh Khuyển.*Linh Thuyền/);
  assert.doesNotMatch(f.dialogs.at(-1).text, /Chưa hỗ trợ Huyễn Hình/);
});

test('Tâm Ma advanced lobby toggle requires an explicit capability and reacts when capabilities change', () => {
  const f = fixture(), current = state('cho');
  current.cai.nangCao = true;
  const advancedRow = () => f.elements('tmk-cai-hang').find(row => row.children[0].textContent === 'Nâng cao');
  f.ns.TamMaUI.onGoi(current);
  assert.equal(advancedRow(), undefined, 'legacy settings alone cannot advertise an available toggle');
  current.caiHoTro = ['soMa', 'banGiay', 'vaiPhu', 'loVai'];
  f.ns.TamMaUI.onGoi(current);
  assert.equal(advancedRow(), undefined);
  current.caiHoTro.push('nangCao');
  f.ns.TamMaUI.onGoi(current);
  assert.ok(advancedRow(), 'a capability-only update must invalidate the cached lobby controls');
  advancedRow().children.find(button => button.textContent === 'Không').click();
  assert.equal(f.sent.at(-1).cmd, 'tamma.caiDat');
  assert.equal(f.sent.at(-1).payload.nangCao, false);
  current.caiHoTro = current.caiHoTro.filter(capability => capability !== 'nangCao');
  f.ns.TamMaUI.onGoi(current);
  assert.equal(advancedRow(), undefined, 'withdrawing the capability removes the control');
});

test('Tâm Ma advanced toggle and Huyễn Hình use the accepted capability and observed-mask contract', () => {
  const f = fixture(), lobby = state('cho');
  lobby.caiHoTro = ['soMa', 'banGiay', 'vaiPhu', 'loVai', 'nangCao'];
  f.ns.TamMaUI.onGoi(lobby);
  const row = f.elements('tmk-cai-hang').find(row => row.children[0].textContent === 'Nâng cao');
  assert.ok(row);
  assert.ok(row.children.slice(1).every(button => !button.disabled));
  row.children.find(button => button.textContent === 'Có').click();
  assert.equal(f.sent.at(-1).cmd, 'tamma.caiDat');
  assert.equal(f.sent.at(-1).payload.nangCao, true);

  const current = state('dem');
  current.cai.nangCao = true;
  current.lenhHoTro = ['huyen', 'soi', 'chieuHon', 'doan_kieu', 'duc_kinh'];
  Object.assign(current.toi, { vai: 'ma', maKhi: 2, daThay: [0, 1], huyenSau: 0 });
  f.ns.TamMaUI.onGoi(current);
  const disguise = f.elements('huyen')[0];
  assert.equal(disguise.style.display, '');
  assert.match(f.elements('tmk-trang')[0].textContent, /Ma Khí 2\/2/);
  disguise.click();
  const targets = f.elements('tmk-g-den-o');
  assert.deepEqual(targets.map(button => button.textContent), ['Xanh']);
  targets[0].click();
  assert.equal(f.sent.at(-1).cmd, 'tamma.huyen');
  assert.equal(f.sent.at(-1).payload.mat, 1);
  current.serverNow = Date.now();
  current.toi.huyen = { mat: 1, het: current.serverNow + 20000 };
  current.toi.huyenSau = current.serverNow + 40000;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(disguise.disabled, true);
  assert.match(disguise.textContent, /Đội lốt 20/);
  assert.match(f.elements('tmk-trang')[0].textContent, /Đang đội lốt Xanh/);
  current.toi.huyen = null;
  current.toi.huyenSau = 0;
  current.toi.maKhi = 1;
  f.ns.TamMaUI.onGoi(current);
  const count = f.sent.length;
  disguise.click();
  assert.equal(f.sent.length, count);
  assert.equal(f.elements('tmk-g-den-o').length, 0);
});

test('Tâm Ma advanced sabotage exposes supported repairs and omits an unavailable ferry', () => {
  const f = fixture(), current = state('dem');
  current.cai.nangCao = true;
  current.lenhHoTro = ['huyen', 'soi', 'chieuHon', 'doan_kieu', 'duc_kinh'];
  current.toi.vai = 'ma';
  f.ns.TamMaUI.onGoi(current);
  f.elements('kiep')[0].click();
  assert.deepEqual(f.elements('tmk-nut-dai').map(button => button.children[0].textContent), ['Âm Vụ', 'Trận Nhãn Nứt', 'Đục Thủy Kính']);
  assert.equal(f.elements('tmk-nut-nho').length, f.ns.TamMa.md().tm.cau.length);
  f.elements('tmk-nut-nho')[2].click();
  assert.equal(f.sent.at(-1).cmd, 'tamma.kiep');
  assert.equal(f.sent.at(-1).payload.loai, 'doan_kieu');
  assert.equal(f.sent.at(-1).payload.cau, 2);
  f.elements('kiep')[0].click();
  f.elements('tmk-nut-dai')[2].click();
  assert.equal(f.sent.at(-1).payload.loai, 'duc_kinh');
  current.toi.song = false;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('kiep')[0].style.display, 'none');
});

test('Tâm Ma advanced ferry, hound food and optional proof settings send only their public commands', () => {
  const f=fixture(), lobby=state('cho');
  lobby.caiHoTro=['soMa','banGiay','vaiPhu','loVai','nangCao','huong','khuyen'];
  f.ns.TamMaUI.onGoi(lobby);
  for(const label of ['Thắp Hương','Linh Khuyển']) {
    const row=f.elements('tmk-cai-hang').find(row=>row.children[0].textContent===label);
    assert.ok(row.children.slice(1).every(button=>!button.disabled));
    row.children.find(button=>button.textContent==='Có').click();
  }
  assert.deepEqual(f.sent.map(item=>[item.cmd,JSON.stringify(item.payload)]),[['tamma.caiDat','{"huong":true}'],['tamma.caiDat','{"khuyen":true}']]);
  const current=state('dem');current.cai.nangCao=true;current.cai.khuyen=true;
  current.lenhHoTro=['thuyen','banhBao','ket_thuyen'];
  Object.assign(current.toi,{vai:'ma',banhBaoDung:false});
  current.thuyen={pha:'do',ben:'A',tu:0,den:1,bat:Date.now(),het:Date.now()+6000};
  Object.assign(f.ns.SceneWorld.player,f.ns.TamMa.md().tm.do.benA);
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('dung')[0].textContent,'Lên đò');
  f.elements('dung')[0].click();assert.equal(f.sent.at(-1).cmd,'tamma.thuyen');
  current.toi.thuyen=true;current.toi.thuyenSo=0;f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('dung')[0].textContent,'Xuống đò');
  f.elements('dung')[0].click();assert.equal(f.sent.at(-1).cmd,'tamma.thuyen');
  current.toi.thuyen=false;f.ns.TamMaUI.onGoi(current);
  f.ns.TamMaUI.onGoi({k:'khuyen',x:f.ns.SceneWorld.player.x,y:f.ns.SceneWorld.player.y,dir:0,tt:'di'});
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('banh')[0].style.display,'');
  f.elements('banh')[0].click();assert.equal(f.sent.at(-1).cmd,'tamma.banhBao');
  current.toi.banhBaoDung=true;f.ns.TamMaUI.onGoi(current);assert.equal(f.elements('banh')[0].style.display,'none');
  current.thuyen.pha='di';f.ns.TamMaUI.onGoi(current);f.elements('kiep')[0].click();
  const stuck=f.elements('tmk-nut-dai').find(button=>button.children[0].textContent==='Kẹt Thuyền');
  assert.ok(stuck);stuck.click();assert.equal(f.sent.at(-1).payload.loai,'ket_thuyen');
});

test('Tâm Ma mirror and ghost summon controls follow server support, proximity and one-use state', () => {
  const f = fixture(), current = state('dem');
  current.cai.nangCao = true;
  current.lenhHoTro = ['soi', 'chieuHon'];
  const mirror = f.ns.TamMa.md().tm.kinh.soi;
  Object.assign(f.ns.SceneWorld.player, mirror);
  f.ns.TamMaUI.onGoi(current);
  const use = f.elements('dung')[0];
  assert.equal(use.textContent, 'Soi Thủy Kính');
  use.click();
  assert.equal(f.sent.at(-1).cmd, 'tamma.soi');
  assert.equal(f.sent.at(-1).payload.bat, true);
  current.toi.soi = true;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(use.textContent, 'Thôi soi');
  use.click();
  assert.equal(f.sent.at(-1).payload.bat, false);
  current.toi.song = false;
  current.toi.soi = false;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('hon')[0].style.display, '');
  f.elements('hon')[0].click();
  assert.equal(f.sent.at(-1).cmd, 'tamma.chieuHon');
  current.toi.chieuHonDung = true;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('hon')[0].style.display, 'none');
  current.lenhHoTro = [];
  f.ns.TamMaUI.onGoi(current);
  assert.equal(use.style.display, 'none');
});

test('Tâm Ma guardian and medium controls use the public role commands and stop after use or death', () => {
  const f = fixture(), current = state('dem');
  current.toi.phu = 'ho_phap';
  current.toi.hoPhapDung = false;
  f.ns.Gateway.remotes.p1 = { name: 'Xanh', x: 1168, y: 1104 };
  f.ns.TamMaUI.onGoi(current);
  const guardian = f.elements('phap')[0];
  assert.equal(guardian.style.display, '');
  guardian.click();
  assert.equal(f.sent[0].cmd, 'tamma.hoPhap');
  assert.equal(f.sent[0].payload.id, 'p1');
  current.toi.hoPhapDung = true;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(guardian.style.display, 'none');

  current.toi.phu = 'van_hon';
  f.ns.TamMaUI.onGoi({ k: 'xac', id: 'p2', mat: 2, x: 1168, y: 1104 });
  f.ns.TamMaUI.onGoi(current);
  const medium = f.elements('van')[0];
  assert.equal(medium.style.display, '');
  medium.click();
  assert.equal(f.sent[1].cmd, 'tamma.vanHon');
  current.toi.song = false;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(medium.style.display, 'none');
});

test('Tâm Ma Chưởng Đăng sees the lamp wall remotely and sealed role display follows the server', () => {
  const f = fixture(), current = state('dem');
  current.toi.phu = 'chuong_dang';
  f.ns.TamMaUI.onGoi(current);
  f.ns.TamMaUI.onGoi({ k: 'den', co: [0, 1], tat: [1] });
  f.ns.TamMaUI.onGoi(current);
  const lamps = f.elements('tmk-den')[0];
  assert.equal(lamps.style.display, '');
  assert.match(lamps.textContent, /Hồn Đăng Bích/);
  assert.deepEqual(f.elements('tat').map(el => el.textContent), ['Xanh']);
  current.toi.song = false;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(lamps.style.display, 'none');

  const meeting = state('hop');
  meeting.hop.pha = 'ket';
  meeting.hop.ketQua = { an: 1, bo: 0, phieu: { 1: 4 }, vai: 'ma' };
  f.ns.TamMaUI.onGoi(meeting);
  assert.match(f.elements('tmk-hop-kq')[0].textContent, /Vai: Tâm Ma/);
  delete meeting.hop.ketQua.vai;
  f.ns.TamMaUI.onGoi(meeting);
  assert.doesNotMatch(f.elements('tmk-hop-kq')[0].textContent, /Vai:/);
});

test('Tâm Ma personal task completion offers the public talisman choices and tracks the server shield', () => {
  const f = fixture(), current = state('dem');
  current.toi.linhPhu = 'chon';
  f.ns.TamMaUI.onGoi(current);
  const choices = f.elements('tmk-nut-dai');
  assert.deepEqual(choices.map(button => button.children[0].textContent), ['Hộ Thân Phù', 'Chiếu Ảnh Phù']);
  assert.match(f.elements('tmk-modal')[0].textContent, /Tông Vụ xong — chọn một lá Linh Phù/);
  choices[0].click();
  assert.deepEqual(f.sent.map(item => [item.cmd, JSON.stringify(item.payload)]), [['tamma.linhPhu', '{"loai":"ho_than"}']]);
  assert.equal(f.elements('tmk-modal').length, 0);
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('tmk-modal').length, 0, 'a repeated state does not reopen the dismissed automatic choice');
  assert.equal(f.elements('linhphu')[0].style.display, '');
  f.elements('linhphu')[0].click();
  assert.equal(f.elements('tmk-nut-dai').length, 2, 'the player can reopen a deferred choice');
  current.toi.linhPhu = 'ho_than';
  current.toi.khienThan = true;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('tmk-modal').length, 0, 'an authoritative selection closes a stale choice dialog');
  assert.equal(f.elements('linhphu')[0].style.display, 'none');
  assert.match(f.elements('tmk-trang')[0].textContent, /Hộ Thân Phù/);
  current.toi.khienThan = false;
  f.ns.TamMaUI.onGoi(current);
  assert.doesNotMatch(f.elements('tmk-trang')[0].textContent, /Hộ Thân Phù/);
});

test('Tâm Ma Chiếu Ảnh targets a nearby player and shows only the accepted server result', () => {
  const f = fixture(), current = state('dem');
  current.toi.linhPhu = 'chon';
  f.ns.TamMaUI.onGoi(current);
  f.elements('tmk-nut-dai')[1].click();
  assert.equal(f.sent[0].cmd, 'tamma.linhPhu');
  assert.equal(f.sent[0].payload.loai, 'chieu_anh');
  current.toi.linhPhu = 'chieu_anh';
  current.toi.chieuAnhCon = 1;
  f.ns.Gateway.remotes.p1 = { name: 'Xanh', x: 1200, y: 1104 };
  f.ns.Gateway.remotes.p2 = { name: 'Vàng', x: 1400, y: 1104 };
  f.ns.TamMaUI.onGoi(current);
  const inspect = f.elements('anh')[0];
  assert.equal(inspect.style.display, '');
  assert.match(f.elements('tmk-trang')[0].textContent, /Chiếu Ảnh Phù/);
  let response = { ok: false, why: 'Đứng gần hơn.' };
  f.ns.Gateway.cmd = (cmd, payload, callback) => { f.sent.push({ cmd, payload }); callback?.(response); };
  inspect.click();
  assert.equal(f.sent.at(-1).cmd, 'tamma.chieuAnh');
  assert.equal(f.sent.at(-1).payload.id, 'p1');
  assert.equal(descendants(f.body).some(el => el.id === 'tmk-banner'), false);
  for (const vented of [true, false]) {
    response = { ok: true, mat: 1, co: vented };
    inspect.click();
    const banner = descendants(f.body).find(el => el.id === 'tmk-banner');
    assert.match(banner.textContent, /Chiếu Ảnh PhùXanh/);
    assert.match(banner.textContent, vented ? /vừa Huyết Ảnh Độn trong 30 giây/ : /không độn trong 30 giây/);
    banner.remove();
  }
  current.toi.chieuAnhCon = 0;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(inspect.style.display, 'none');
  assert.doesNotMatch(f.elements('tmk-trang')[0].textContent, /Chiếu Ảnh Phù/);
  current.toi.chieuAnhCon = 1;
  f.ns.Gateway.remotes.p1.x = 1300;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(inspect.style.display, 'none', 'a target beyond 80 units does not enable inspection');
});

test('Tâm Ma talisman choice is closed on death and never opens during meetings or results', () => {
  const f = fixture(), current = state('dem');
  current.toi.linhPhu = 'chon';
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('tmk-nut-dai').length, 2);
  current.toi.song = false;
  f.ns.TamMaUI.onGoi(current);
  assert.equal(f.elements('tmk-modal').length, 0);
  assert.equal(f.elements('linhphu')[0].style.display, 'none');
  for (const phase of ['dem', 'hop', 'xong']) {
    const other = fixture(), next = state(phase, phase !== 'dem');
    next.toi.linhPhu = 'chon';
    other.ns.TamMaUI.onGoi(next);
    assert.equal(other.elements('tmk-modal').filter(el => el.classList.contains('phu')).length, 0);
    other.elements('linhphu')[0].click();
    assert.equal(other.sent.length, 0, 'a stale hidden choice button cannot send a command');
    assert.equal(other.elements('tmk-modal').filter(el => el.classList.contains('phu')).length, 0);
  }
});
