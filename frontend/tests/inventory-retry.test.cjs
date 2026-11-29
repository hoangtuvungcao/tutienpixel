const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');
const start = source.indexOf('n.cmd = function (command, payload, onReply)');
assert.notEqual(start, -1);
let end = source.indexOf('{', start);
let depth = 0;
for (; end < source.length; end++) {
  if (source[end] === '{') depth++;
  if (source[end] === '}' && --depth === 0) break;
}
assert.equal(depth, 0);
const commandSource = source.slice(start, end + 1);

function fixture() {
  const sent = [];
  const responses = [];
  const auth = { user: { id: 'account-a' } };
  const gateway = { socket: { readyState: 1 } };
  const callbacks = {};
  let online = true;
  const globals = { e: { Auth: auth }, n: gateway, E: callbacks, K: 0,
    fe(message) {
      if (!online) return false;
      sent.push(message);
      return true;
    } };
  vm.runInNewContext(commandSource + ';', globals);
  return { sent, responses, auth, gateway, callbacks,
    send(command = 'hop.mo', payload = { itemId: 'hop_qua_tan_thu' }, callback = (reply) => responses.push(reply)) {
      gateway.cmd(command, payload, callback);
      return sent.at(-1)?.rid;
    },
    reply(reply, rid = sent.at(-1).rid) {
      const callback = callbacks[rid];
      delete callbacks[rid];
      callback?.(reply);
    },
    setOnline(value) { online = value; } };
}

test('pending, retryable and missing inventory replies retain one transport receipt', () => {
  const f = fixture();
  const payload = { itemId: 'hop_qua_tan_thu' };
  const first = f.send('hop.mo', payload);
  for (const reply of [undefined, { ok: false, retryable: true }, { ok: false, applied: true, pending: true }]) {
    f.reply(reply);
    const sentBeforeRetry = f.sent.length;
    assert.equal(f.send('hop.mo', payload), first);
    assert.equal(f.sent.length, sentBeforeRetry + 1, 'only an explicit caller retry sends another message');
  }
  assert.deepEqual(payload, { itemId: 'hop_qua_tan_thu' }, 'Gateway must not mutate the caller payload');
});

test('a confirmed success or definitive failure gives the next click a new rid', () => {
  const f = fixture();
  for (const reply of [{ ok: true }, { ok: false, why: 'Không có vật phẩm.' }]) {
    const old = f.send('item.tayNiem', { itemId: 'thiet_kiem' });
    f.reply(reply);
    assert.notEqual(f.send('item.tayNiem', { itemId: 'thiet_kiem' }), old);
    f.reply({ ok: true });
  }
});

test('each item and command has a separate pending action', () => {
  const f = fixture();
  const box = f.send('hop.mo', { itemId: 'hop_qua_tan_thu' });
  const otherBox = f.send('hop.mo', { itemId: 'hop_bi_tich_hau_ky' });
  const cleansing = f.send('item.tayNiem', { itemId: 'hop_qua_tan_thu' });
  assert.notEqual(box, otherBox);
  assert.notEqual(box, cleansing);
  assert.equal(f.send('hop.mo', { itemId: 'hop_qua_tan_thu' }), box);
});

test('alchemy retries preserve the receipt for each recipe and batch size', () => {
  const f = fixture();
  const first = f.send('brew', { recipeId: 'ghep_yeu_dan' });
  f.reply({ ok: false, pending: true });
  assert.equal(f.send('brew', { recipeId: 'ghep_yeu_dan' }), first);
  assert.notEqual(f.send('brew', { recipeId: 'ghep_yeu_dan_phu' }), first);
  assert.notEqual(f.send('brew', { recipeId: 'ghep_yeu_dan', n: 2 }), first);
  assert.equal(f.send('brew', { recipeId: 'ghep_yeu_dan', n: 1 }), first);
  f.reply({ ok: true, success: false, n: 0 });
  assert.notEqual(f.send('brew', { recipeId: 'ghep_yeu_dan' }), first,
    'an authoritative failed fusion is complete and the next craft spends another batch');
});

test('puppet summon retries cannot charge SP again and recalls use separate receipts', () => {
  const f = fixture();
  const payload = { id: 'khoi_loi_bich_moc' };
  const summon = f.send('khoiloi.goi', payload);
  f.reply({ ok: false, pending: true });
  assert.equal(f.send('khoiloi.goi', payload), summon);
  assert.notEqual(f.send('khoiloi.thu', payload), summon);
  assert.notEqual(f.send('khoiloi.goi', { id: 'khoi_loi_huyen_thiet' }), summon);
  assert.equal(f.send('khoiloi.goi', payload), summon);
  f.reply({ ok: true });
  assert.notEqual(f.send('khoiloi.goi', payload), summon);
});

test('TamLo quantity exchanges retain distinct receipts for each offer and quantity', () => {
  const f = fixture();
  const first = f.send('tamlo.doi', { id: 'manh_yeu_dan_cap_3', n: 3 });
  f.reply({ ok: false, pending: true });
  assert.equal(f.send('tamlo.doi', { id: 'manh_yeu_dan_cap_3', n: 3 }), first);
  assert.notEqual(f.send('tamlo.doi', { id: 'manh_yeu_dan_cap_3', n: 1 }), first);
  assert.equal(f.send('tamlo.doi', { id: 'manh_yeu_dan_cap_3' }), f.sent.at(-2).rid);
  assert.notEqual(f.send('tamlo.doi', { id: 'tu_khi_dan', n: 3 }), first);
});

test('hon training, acquisition, return and dao switching retry the same complete intent', () => {
  const f = fixture();
  for (const [command, payload] of [['hon.luyen', { loai: 'phien', n: 5 }], ['hon.thinhPhien', {}], ['hon.traVat', {}], ['hon.doiDao', { sang: 'chinh' }], ['hon.tuDong', { bat: 1 }], ['nghiep.cung', { diem: 10 }], ['nghiep.uongDan', {}]]) {
    const rid = f.send(command, payload); f.reply({ ok: false, retryable: true });
    assert.equal(f.send(command, payload), rid);
    f.reply({ ok: true }); assert.notEqual(f.send(command, payload), rid); f.reply({ ok: true });
  }
  const first = f.send('hon.doiDao', { sang: 'ma' });
  assert.notEqual(f.send('hon.doiDao', { sang: 'chinh' }), first);
  assert.notEqual(f.send('hon.luyen', { loai: 'phien' }), f.send('hon.luyen', { loai: 'hap' }));
  assert.notEqual(f.send('hon.tuDong', { bat: 0 }), f.send('hon.tuDong', { bat: 1 }));
});

test('scope changes discard old socket and account receipts and ignore their late callbacks', () => {
  const f = fixture();
  const oldRid = f.send();
  const oldReply = f.callbacks[oldRid];
  f.gateway.socket = { readyState: 1 };
  const newRid = f.send();
  assert.notEqual(newRid, oldRid, 'a server session must never inherit another socket receipt');
  assert.equal(f.callbacks[oldRid], undefined);
  oldReply({ ok: true });
  assert.equal(f.responses.length, 0);
  f.reply({ ok: false, pending: true });
  assert.equal(f.send(), newRid, 'an old ACK cannot release the new pending action');
  const accountAReply = f.callbacks[newRid];
  f.auth.user.id = 'account-b';
  const accountBRid = f.send();
  assert.notEqual(accountBRid, newRid);
  accountAReply({ ok: true });
  f.reply({ ok: false, retryable: true });
  assert.equal(f.send(), accountBRid);
  f.auth.user.id = 'account-a';
  assert.notEqual(f.send(), newRid, 'switching back does not resurrect a discarded account session');
});

test('a delayed callback cannot release a newer confirmed action for the same item', () => {
  const f = fixture();
  const first = f.send();
  const oldReply = f.callbacks[first];
  f.reply({ ok: true });
  const second = f.send();
  oldReply({ ok: true });
  f.reply(undefined);
  assert.equal(f.send(), second);
});

test('same-socket send failures retain the rid without retrying automatically', () => {
  const f = fixture();
  const first = f.send();
  f.reply({ ok: false, pending: true });
  f.setOnline(false);
  f.send();
  assert.equal(f.sent.length, 1);
  assert.equal(f.responses.at(-1).retryable, true);
  f.setOnline(true);
  assert.equal(f.send(), first);
});

test('fire-and-forget cleansing still observes server ACKs before releasing its rid', () => {
  const f = fixture();
  const first = f.send('item.tayNiem', { itemId: 'thiet_kiem' }, null);
  assert.equal(typeof f.callbacks[first], 'function');
  f.reply({ ok: false, pending: true });
  assert.equal(f.send('item.tayNiem', { itemId: 'thiet_kiem' }, null), first);
  f.reply({ ok: true });
  assert.notEqual(f.send('item.tayNiem', { itemId: 'thiet_kiem' }, null), first);
});

test('missing authenticated socket refuses inventory sends while unrelated commands retain their behavior', () => {
  const f = fixture();
  f.auth.user = null;
  f.send();
  assert.equal(f.sent.length, 0);
  assert.equal(f.responses.at(-1).retryable, true);
  f.auth.user = { id: 'account-a' };
  f.gateway.socket = null;
  f.send();
  assert.equal(f.sent.length, 0);
  const payload = { bang: 'tui', rid: 900 };
  const first = f.send('ui.mo', payload);
  f.reply({ ok: false, pending: true });
  assert.notEqual(f.send('ui.mo', payload), first, 'only the two inventory commands reuse rids');
  assert.deepEqual(payload, { bang: 'tui', rid: 900 });
  f.setOnline(false);
  f.send('ui.mo', payload);
  assert.equal(f.responses.at(-1).why, 'mất kết nối');
  assert.equal(f.responses.at(-1).retryable, undefined, 'the legacy generic failure reply is unchanged');
});
