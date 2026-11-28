const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');
const start = source.indexOf('function y(ctx, command, payload, onReply)');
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
  const callbacks = [];
  const responses = [];
  let next = 0;
  let sequence = 1;
  const preflights = [];
  const ctx = { token: 1, cmd(name, payload, callback) {
    if (name === 'market.cuatoi') {
      preflights.push({ name, payload });
      callback({ ok: true, nextRequestSeq: sequence });
      return;
    }
    sent.push({ name, payload });
    callbacks.push((reply) => {
      if (reply && reply.ok === true && Number.isSafeInteger(payload.requestSeq)) sequence = Math.max(sequence, payload.requestSeq + 1);
      callback(reply);
    });
  } };
  const ui = { _ctx: ctx };
  const auth = { user: { id: 'account-a' } };
  const globals = { t: { Auth: auth }, e: ui, s: () => `generated-${++next}`, v() {} };
  vm.runInNewContext(commandSource + '\nglobalThis.sendMarketCommand = y;', globals);
  return { ctx, ui, auth, sent, callbacks, responses, preflights,
    reopen() { ui._ctx = { token: 1, cmd: ctx.cmd }; },
    send: (cmd, payload) => globals.sendMarketCommand(ui._ctx, cmd, payload, (reply) => responses.push(reply)) };
}

test('retryable and missing replies reuse a post request until its success is confirmed', () => {
  const f = fixture();
  const post = (requestId, price = 100) => ({ itemId: 'linh_ngu', qty: 2, price, requestId });
  const original = post('first');
  f.send('market.dang', original);
  f.callbacks.shift()({ ok: false, retryable: true });
  f.send('market.dang', post('second'));
  assert.equal(f.sent.at(-1).payload.requestId, 'first');
  f.callbacks.shift()(undefined);
  f.send('market.dang', post('third'));
  assert.equal(f.sent.at(-1).payload.requestId, 'first');
  f.callbacks.shift()({ ok: true });
  f.send('market.dang', post('new-intent'));
  assert.equal(f.sent.at(-1).payload.requestId, 'new-intent');
  assert.equal(f.sent.at(-1).payload.requestSeq, 2);
  assert.equal(f.preflights.length, 2, 'ambiguous retries retain the first durable sequence');
  assert.deepEqual(original, post('first'), 'the retry wrapper must not mutate the caller payload');
});

test('different intents keep separate receipts while an ambiguous buy survives redraw', () => {
  const f = fixture();
  f.send('market.mua', { listingId: 'a', requestId: 'buy-a' });
  f.ctx.token++;
  f.callbacks.shift()(undefined);
  assert.equal(f.responses.length, 0, 'a stale callback cannot update the redrawn view');
  f.send('market.mua', { listingId: 'b', requestId: 'buy-b' });
  f.callbacks.shift()({ ok: false });
  f.send('market.rut', { listingId: 'a', requestId: 'withdraw-a' });
  f.callbacks.shift()({ ok: false });
  f.send('market.mua', { listingId: 'a', requestId: 'replacement' });
  assert.equal(f.sent.at(-1).payload.requestId, 'buy-a');
  f.callbacks.shift()({ ok: true });
  f.send('market.mua', { listingId: 'a', requestId: 'next-buy' });
  assert.equal(f.sent.at(-1).payload.requestId, 'next-buy');
});

test('claim requests gain an idempotency key and read-only queries remain unchanged', () => {
  const f = fixture();
  f.send('market.nhan', {});
  const first = f.sent.at(-1).payload.requestId;
  assert.equal(first, 'generated-1');
  assert.equal(f.sent.at(-1).payload.requestSeq, 1);
  f.callbacks.shift()({ ok: false, retryable: true });
  f.send('market.nhan', {});
  assert.equal(f.sent.at(-1).payload.requestId, first);
  f.callbacks.shift()({ ok: true });
  f.send('market.nhan', {});
  assert.notEqual(f.sent.at(-1).payload.requestId, first);
  const query = { trang: 0 };
  f.send('market.xem', query);
  assert.equal(f.sent.at(-1).payload, query);
  assert.equal(query.requestId, undefined);
  assert.equal(query.requestSeq, undefined);
});

test('unconfirmed transactions survive close/reopen and remain scoped to their account', () => {
  const f = fixture();
  const post = (requestId) => ({ itemId: 'linh_ngu', qty: 2, price: 100, requestId });
  f.send('market.dang', post('account-a-first'));
  f.reopen();
  f.callbacks.shift()(undefined);
  assert.equal(f.responses.length, 0, 'a closed dialog cannot receive the old callback');
  f.send('market.dang', post('account-a-reopened'));
  assert.equal(f.sent.at(-1).payload.requestId, 'account-a-first');
  f.callbacks.shift()({ ok: false, retryable: true });
  f.auth.user.id = 'account-b';
  f.reopen();
  f.send('market.dang', post('account-b-first'));
  assert.equal(f.sent.at(-1).payload.requestId, 'account-b-first');
  f.callbacks.shift()({ ok: false, retryable: true });
  f.auth.user.id = 'account-a';
  f.reopen();
  f.send('market.dang', post('account-a-again'));
  assert.equal(f.sent.at(-1).payload.requestId, 'account-a-first');
});

test('a late duplicate success cannot clear a newer transaction for the same intent', () => {
  const f = fixture();
  f.send('market.nhan', {});
  const oldCallback = f.callbacks.shift();
  const originalId = f.sent.at(-1).payload.requestId;
  f.reopen();
  oldCallback({ ok: true });
  assert.equal(f.responses.length, 0, 'closed views stay closed after successful replies');
  f.send('market.nhan', {});
  const newerId = f.sent.at(-1).payload.requestId;
  assert.notEqual(newerId, originalId);
  oldCallback({ ok: true });
  f.callbacks.shift()(undefined);
  f.send('market.nhan', {});
  assert.equal(f.sent.at(-1).payload.requestId, newerId);
});
