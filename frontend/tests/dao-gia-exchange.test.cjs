const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const root = path.join(__dirname, '../..');
const data = JSON.parse(fs.readFileSync(path.join(root, 'data/game_data.json'), 'utf8'));
const world = JSON.parse(fs.readFileSync(path.join(root, 'data/world_data.json'), 'utf8'));
const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');

function functionSource(name) {
  const start = source.indexOf(`function ${name}(`);
  assert.notEqual(start, -1, name);
  let end = source.indexOf('{', start), depth = 0;
  for (; end < source.length; end++) {
    if (source[end] === '{') depth++;
    if (source[end] === '}' && --depth === 0) break;
  }
  assert.equal(depth, 0);
  return source.slice(start, end + 1);
}

function fixture() {
  const bag = { kiem_hap: 1, tru_ma_lenh: 1200, hiep_nghia_lenh: 150 };
  const sent = [], replies = [], captions = [], audio = [];
  let refreshed = 0;
  const ns = { ITEMS: data.ITEMS, REALMS: data.REALMS,
    realmIndexById: (id) => data.REALMS.findIndex((r) => r.id === id),
    realmById: (id) => data.REALMS.find((r) => r.id === id),
    Auth: { user: { id: 'account-a' } }, Progress: { realmId: 'truc_co_1', stones: 1000000 },
    Inventory: { count: (id) => bag[id] || 0, has: (id, n) => (bag[id] || 0) >= n },
    HUD: { setCaption: (s) => captions.push(s), refreshBag: () => refreshed++ },
    Audio: { play: (s) => audio.push(s) }, VFX: { spawnRing() {} },
    Gateway: { connected: true, ready: true, socket: {}, cmd(command, payload, callback) {
      sent.push({ command, payload, callback });
    } },
  };
  ns.ChinhDao = {
    laDao: (id) => world.ChinhDao.DAO.includes(id),
    pheCua: (id) => world.ChinhDao.PHE[id] || '',
    phe: () => world.ChinhDao.PHE[world.ChinhDao.DAO.find((id) => bag[world.ChinhDao.VAT[id]] > 0)] || '',
    vatCuaPhe: () => 'tín vật Chính phái',
  };
  const context = vm.createContext({ __ns_: ns, n: ns,
    h: () => ns.Gateway.connected && ns.Gateway.ready,
    Vn: (reply) => replies.push(reply), $a() {}, Math, Date });
  const formations = fs.readFileSync(path.join(__dirname, '../src/engine/02_items_skills_and_quests.js'), 'utf8');
  const start = formations.indexOf('// Module #29: Formations,');
  const end = formations.indexOf('\n} catch (err)', start);
  const block = formations.slice(start, end);
  vm.runInContext(block.slice(block.indexOf('!function')), context);
  vm.runInContext(['daoGiaPendingRequest', 'sendDaoGiaExchange', 'Ya'].map(functionSource).join('\n') +
    '\nglobalThis.daoGiaChoice = Ya; globalThis.daoGiaPending = daoGiaPendingRequest;', context);
  return { ns, bag, sent, replies, captions, audio,
    get refreshed() { return refreshed; },
    choice: () => context.daoGiaChoice({ id: 'chinh_dao_ho_phap', x: 100, y: 100 }),
    pending: () => context.daoGiaPending(),
    click() { const choice = this.choice(); assert.equal(choice.disabled, false); choice.onChoose(); return sent.at(-1); },
  };
}

test('actual public choice uses catalogue terms, sends only a receipt, and consumes a successful reply', () => {
  const f = fixture(), choice = f.choice();
  assert.equal(choice.gia, 100000);
  assert.deepEqual(JSON.parse(JSON.stringify(choice.vl)), [['tru_ma_lenh', 1000], ['hiep_nghia_lenh', 100]]);
  assert.match(choice.note, /1000 Trừ Ma Lệnh/);
  assert.match(choice.note, /100 Hiệp Nghĩa Lệnh/);
  assert.equal(choice.disabled, false);
  const sent = f.click();
  assert.equal(sent.command, 'daogia.buy');
  assert.deepEqual(Object.keys(sent.payload), ['requestId']);
  assert.match(sent.payload.requestId, /^daogia-/);
  assert.equal(f.bag.tran_ban_dao_gia, undefined, 'online choices never grant a local item');
  sent.callback({ ok: true, id: 'dao_gia', itemId: 'tran_ban_dao_gia', n: 1,
    khoa: true, cost: 100000, stones: 900000, requestId: sent.payload.requestId });
  assert.equal(f.pending(), null);
  assert.equal(f.refreshed, 1);
  assert.equal(f.audio.at(-1), 'coin');
  assert.match(f.captions.at(-1), /Đã đổi/);
});

test('missing, retryable and applied-pending replies retain one ID and do not retry automatically', () => {
  const f = fixture();
  let sent = f.click(); const id = sent.payload.requestId;
  for (const reply of [undefined, { ok: false, retryable: true }, { ok: false, applied: true, pending: true }]) {
    const count = f.sent.length;
    sent.callback(reply);
    assert.equal(f.sent.length, count);
    // A canonical pending state can already own the board and have spent the fee.
    f.bag.tran_ban_dao_gia = 1; f.ns.Progress.stones = 0;
    const choice = f.choice();
    assert.equal(choice.disabled, false);
    assert.match(choice.label, /Xác nhận/);
    assert.match(choice.note, /yêu cầu cũ/);
    sent = f.click();
    assert.equal(sent.payload.requestId, id);
  }
});

test('terminal replies release the request and late replies cannot release a newer exchange', () => {
  const f = fixture();
  for (const result of [{ ok: true }, { ok: false, why: 'Không đủ nguyên liệu.' }]) {
    const old = f.click();
    old.callback(result);
    const next = f.click();
    assert.notEqual(next.payload.requestId, old.payload.requestId);
    old.callback({ ok: true });
    next.callback({ ok: false, pending: true });
    assert.equal(f.click().payload.requestId, next.payload.requestId);
    f.sent.at(-1).callback({ ok: true });
  }
});

test('account and socket scopes suppress late UI callbacks while reconnect reuses the durable ID', () => {
  const f = fixture();
  const a = f.click();
  f.ns.Auth.user = { id: 'account-b' };
  const b = f.click();
  assert.notEqual(a.payload.requestId, b.payload.requestId);
  a.callback({ ok: true });
  assert.equal(f.replies.length, 0);
  b.callback({ ok: false, pending: true });
  f.ns.Auth.user = { id: 'account-a' };
  f.ns.Gateway.socket = {};
  const reconnected = f.click();
  assert.equal(reconnected.payload.requestId, a.payload.requestId);
  const before = f.replies.length;
  a.callback({ ok: true });
  assert.equal(f.replies.length, before);
  reconnected.callback({ ok: true });
  assert.equal(f.pending(), null);
});

test('authenticated disconnect never invokes the offline purchase and preserves a resumable ID', () => {
  const f = fixture();
  f.ns.Gateway.connected = false; f.ns.Gateway.ready = false;
  let localCalls = 0;
  f.ns.Formations.buyDaoGia = () => { localCalls++; return { ok: true }; };
  f.click();
  assert.equal(localCalls, 0);
  assert.equal(f.sent.length, 0);
  assert.equal(f.replies.at(-1).retryable, true);
  const id = f.pending().requestId;
  f.ns.Gateway.connected = true; f.ns.Gateway.ready = true;
  assert.equal(f.click().payload.requestId, id);
});

test('missing account and mismatched receipts do not send anonymously or confirm another request', () => {
  const f = fixture();
  f.ns.Auth.user = null;
  f.click();
  assert.equal(f.sent.length, 0);
  assert.equal(f.replies.at(-1).retryable, true);
  f.ns.Auth.user = { id: 'account-a' };
  const sent = f.click();
  sent.callback({ ok: true, requestId: 'not-this-exchange' });
  assert.equal(f.replies.at(-1).retryable, true);
  assert.equal(f.click().payload.requestId, sent.payload.requestId);
});

test('actual public eligibility accepts every carried Chính token and rejects Ma or low realm', () => {
  for (const [token, allowed] of [['kiem_hap', true], ['thiet_hoan', true], ['van_khuc_thu', true],
    ['bo_de_niem_chau', true], ['hon_phien', false], ['hong_loan_ket', false],
    ['huyet_phach_chau', false], ['van_doc_ho_lo', false]]) {
    const f = fixture(); delete f.bag.kiem_hap; f.bag[token] = 1;
    assert.equal(f.choice().disabled, !allowed, token);
  }
  const f = fixture(); f.ns.Progress.realmId = 'luyen_khi_13';
  assert.equal(f.choice().disabled, true);
});

test('safe large wallets remain eligible without signed-32-bit wraparound', () => {
  const f = fixture();
  for (const stones of [3000000000, Number.MAX_SAFE_INTEGER]) {
    f.ns.Progress.stones = stones;
    assert.equal(f.choice().disabled, false);
  }
  for (const stones of [Infinity, -1, Number.MAX_SAFE_INTEGER + 1, NaN, 100000.5]) {
    f.ns.Progress.stones = stones;
    assert.equal(f.choice().disabled, true);
  }
});
