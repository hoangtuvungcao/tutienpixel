const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
const moduleStart = source.indexOf('// Module #534: LamLangUI');
const start = source.indexOf('function T(command, payload, onReply)', moduleStart);
assert.ok(moduleStart >= 0 && start > moduleStart);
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
  const callbacks = [];
  const responses = [];
  const captions = [];
  const snapshots = [];
  const timers = [];
  const auth = { user: { id: 'account-a' } };
  const ui = {};
  const view = { el: { root: { isConnected: true } } };
  const gateway = { ready: true, cmd(command, payload, callback) {
    sent.push({ command, payload });
    callbacks.push(callback);
  } };
  const globals = { n: { Auth: auth }, t: ui, y: view, l: 0, setTimeout: (callback, delay) => timers.push({ callback, delay }),
    g: () => gateway, d: (caption) => captions.push(caption), C: (snapshot) => snapshots.push(snapshot) };
  vm.runInNewContext(commandSource + '\nglobalThis.sendLamLangCommand = T;', globals);
  return { sent, callbacks, responses, captions, snapshots, timers, auth, ui, view, gateway,
    close() { view.el.root.isConnected = false; },
    reopen() { view.el = { root: { isConnected: true } }; },
    send(command, payload) { globals.sendLamLangCommand(command, payload, (reply) => responses.push(reply)); } };
}

const offer = (requestId, ma = 'tu_khi_dan') => ({ ma, requestId });

test('ambiguous replies keep the same request for a manually retried offer', () => {
  const f = fixture();
  const original = offer('first');
  f.send('lamlang.doi', original);
  f.callbacks.shift()(undefined);
  assert.equal(f.sent.length, 1, 'a missing reply cannot cause an automatic retry loop');
  assert.equal(f.responses.at(-1).retryable, true);
  f.send('lamlang.doi', offer('second'));
  assert.equal(f.sent.at(-1).payload.requestId, 'first');
  f.callbacks.shift()({ ok: false, retryable: true });
  f.send('lamlang.doi', offer('third'));
  assert.equal(f.sent.at(-1).payload.requestId, 'first');
  f.callbacks.shift()({ ok: false, applied: true, pending: true, chienHuan: 92 });
  f.send('lamlang.doi', offer('fourth'));
  assert.equal(f.sent.at(-1).payload.requestId, 'first');
  assert.deepEqual(original, offer('first'), 'caller intent must remain unchanged');
});

test('success and definitive failure release an offer for the next purchase', () => {
  const f = fixture();
  for (const reply of [{ ok: true, chienHuan: 92 }, { ok: false, why: 'Không đủ Chiến Huân.' }]) {
    f.send('lamlang.doi', offer(`first-${reply.ok}`));
    f.callbacks.shift()(reply);
    f.send('lamlang.doi', offer(`next-${reply.ok}`));
    assert.equal(f.sent.at(-1).payload.requestId, `next-${reply.ok}`);
    f.callbacks.shift()({ ok: true });
  }
});

test('different offers retain separate pending requests after redraw and reopen', () => {
  const f = fixture();
  f.send('lamlang.doi', offer('medicine'));
  f.close();
  f.callbacks.shift()(undefined);
  assert.equal(f.responses.length, 0, 'a closed shop stays closed');
  f.reopen();
  f.send('lamlang.doi', offer('ore', 'huyen_thiet_khoang'));
  f.callbacks.shift()({ ok: false, retryable: true });
  f.send('lamlang.doi', offer('medicine-reopened'));
  assert.equal(f.sent.at(-1).payload.requestId, 'medicine');
  f.callbacks.shift()({ ok: false, pending: true });
  f.send('lamlang.doi', offer('ore-reopened', 'huyen_thiet_khoang'));
  assert.equal(f.sent.at(-1).payload.requestId, 'ore');
});

test('a callback from the replaced shop cannot reopen or redraw the new view', () => {
  const f = fixture();
  f.send('lamlang.doi', offer('before-reopen'));
  const oldReply = f.callbacks.shift();
  f.reopen();
  oldReply({ ok: false, pending: true, ll: { wrong: true }, why: 'old view' });
  assert.equal(f.responses.length, 0);
  assert.equal(f.captions.length, 0);
  assert.equal(f.snapshots.length, 0);
  f.send('lamlang.doi', offer('after-reopen'));
  assert.equal(f.sent.at(-1).payload.requestId, 'before-reopen');
});

test('pending IDs and late replies stay with their authenticated account', () => {
  const f = fixture();
  f.send('lamlang.doi', offer('account-a-first'));
  const accountAReply = f.callbacks.shift();
  f.auth.user.id = 'account-b';
  f.reopen();
  f.send('lamlang.doi', offer('account-b-first'));
  assert.equal(f.sent.at(-1).payload.requestId, 'account-b-first');
  accountAReply({ ok: false, pending: true, ll: { wrong: true }, why: 'belongs to a' });
  assert.equal(f.responses.length, 0);
  assert.equal(f.snapshots.length, 0);
  f.callbacks.shift()({ ok: false, retryable: true });
  f.auth.user.id = 'account-a';
  f.reopen();
  f.send('lamlang.doi', offer('account-a-again'));
  assert.equal(f.sent.at(-1).payload.requestId, 'account-a-first');
});

test('a late success cannot release a newer exchange for the same offer', () => {
  const f = fixture();
  f.send('lamlang.doi', offer('old'));
  const oldReply = f.callbacks.shift();
  oldReply({ ok: true });
  f.send('lamlang.doi', offer('new'));
  oldReply({ ok: true });
  f.callbacks.shift()(undefined);
  f.send('lamlang.doi', offer('replacement'));
  assert.equal(f.sent.at(-1).payload.requestId, 'new');
});

test('missing account never sends an exchange or shares an anonymous receipt', () => {
  const f = fixture();
  f.auth.user = null;
  f.send('lamlang.doi', offer('anonymous'));
  assert.equal(f.sent.length, 0);
  assert.equal(f.responses.at(-1).retryable, true);
  f.auth.user = { id: 'account-b' };
  f.send('lamlang.doi', offer('signed-in'));
  assert.equal(f.sent.at(-1).payload.requestId, 'signed-in');
});

test('offline exchange resumes with its original ID after connection returns', () => {
  const f = fixture();
  f.gateway.ready = false;
  f.send('lamlang.doi', offer('offline'));
  assert.equal(f.sent.length, 0);
  assert.equal(f.responses.at(-1).retryable, true);
  f.gateway.ready = true;
  f.send('lamlang.doi', offer('online'));
  assert.equal(f.sent.at(-1).payload.requestId, 'offline');
});

test('the wrapper supplies a missing shop ID and leaves other commands intact', () => {
  const f = fixture();
  const exchange = { ma: 'tu_khi_dan' };
  f.send('lamlang.doi', exchange);
  assert.match(f.sent.at(-1).payload.requestId, /^ll1-/);
  assert.equal(exchange.requestId, undefined);
  f.callbacks.shift()({ ok: false, retryable: true });
  f.send('lamlang.doi', exchange);
  assert.equal(f.sent.at(-1).payload.requestId, f.sent[0].payload.requestId);
  const query = { requestId: 'query-is-not-an-exchange' };
  f.send('lamlang.xem', query);
  assert.equal(f.sent.at(-1).payload, query);
});

test('the native cage click completes the server channel with a separate finish command', () => {
  const f = fixture();
  f.ui.st = { runId: 'trial-a', trongBiCanh: true, gd: 'song_tuyen' };
  f.send('lamlang.moLao', { propId: 'll_lao_1' });
  f.callbacks.shift()({ ok: true, channel: 2000 });
  assert.equal(f.sent.length, 1);
  assert.equal(f.timers[0].delay, 2120);
  f.timers.shift().callback();
  assert.equal(f.sent.length, 2);
  assert.equal(f.sent[1].command, 'lamlang.moLao');
  assert.equal(f.sent[1].payload.propId, 'll_lao_1');
  assert.equal(f.sent[1].payload.phase, 'finish');
  f.callbacks.shift()({ ok: true });
  assert.equal(f.timers.length, 0, 'finishing a channel cannot start another timer');
});

test('cage channel completion stops when account, socket or trial changes', () => {
  for (const change of [
    f => { f.auth.user = { id: 'other-account' }; },
    f => { f.gateway.socket = {}; },
    f => { f.ui.st.runId = 'trial-b'; },
    f => { f.ui.st.trongBiCanh = false; },
    f => { f.ui.st.gd = 'xong'; },
    f => { f.gateway.ready = false; },
  ]) {
    const f = fixture();
    f.ui.st = { runId: 'trial-a', trongBiCanh: true, gd: 'song_tuyen' };
    f.send('lamlang.moLao', { propId: 'll_lao_2' });
    f.callbacks.shift()({ ok: true, channel: 2000 });
    change(f);
    f.timers.shift().callback();
    assert.equal(f.sent.length, 1);
  }
});
