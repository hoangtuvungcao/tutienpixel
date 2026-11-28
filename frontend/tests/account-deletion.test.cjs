const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const vm = require('node:vm');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');
function moduleBody(number) {
  const start = source.indexOf(`// Module #${number}:`);
  assert(start >= 0);
  return source.slice(source.indexOf('!function', start), source.indexOf('\n} catch (err)', start));
}
const flush = async () => { for (let i = 0; i < 16; i++) await Promise.resolve(); };
function deferred() {
  let resolve, reject;
  const promise = new Promise((done, fail) => { resolve = done; reject = fail; });
  return { promise, resolve, reject };
}
function response(status, data) {
  return { ok: status >= 200 && status < 300, status, json: async () => data };
}

async function fixture() {
  let now = 1e6, sequence = 0, sessionHook = null, fetchHook = null, signOutHook = null;
  const timers = new Map(), values = new Map(), sockets = [], requests = [], events = [], listeners = [];
  const namespace = {
    CloudSave: { stop: () => events.push('save-stop'), clearLocal: id => events.push(['save-clear', id]) },
    Net: { online: true, viError: error => error.message || String(error), client: { auth: {
      onAuthStateChange: listener => listeners.push(listener),
      getSession: () => sessionHook ? sessionHook() : Promise.resolve({ data: { session: storedSession() } }),
      signOut: options => {
        events.push(['sign-out', options.scope]);
        values.delete('pntt_session_v1');
        for (const listener of listeners) listener('SIGNED_OUT', null);
        return signOutHook ? signOutHook() : Promise.resolve({});
      },
    } } },
  };
  function storedSession() { return JSON.parse(values.get('pntt_session_v1') || 'null'); }
  function setAccount(id = 'account-a', token = 'session-a', name = 'guest-a') {
    const user = { id, email: `${name}@players.phamnhan.game`, user_metadata: { username: name, guest: true } };
    const session = { access_token: token, user };
    values.set('pntt_session_v1', JSON.stringify(session));
    if (namespace.Auth) {
      namespace.Auth.user = user;
      namespace.Auth.username = name;
      for (const listener of listeners) listener('SIGNED_IN', session);
    }
    return session;
  }
  setAccount();
  values.set('pntt.guest.v1', JSON.stringify({ name: 'guest-a', pass: 'test-only' }));
  class Socket {
    constructor(url) { this.url = url; this.readyState = 0; this.sent = []; this.closes = []; sockets.push(this); }
    open() { this.readyState = 1; this.onopen?.(); }
    send(message) { this.sent.push(JSON.parse(message)); }
    close(code, reason) { this.closes.push({ code, reason }); this.readyState = 2; }
    finishClose() { this.readyState = 3; this.onclose?.({ code: 1000, reason: '' }); }
  }
  const context = {
    __ns_: namespace, console: { warn() {}, error() {} }, WebSocket: Socket, AbortController,
    Date: class extends Date { static now() { return now; } },
    window: { PNTT_RUNTIME_CONFIG: { serverUrl: 'ws://127.0.0.1:3001/' },
      localStorage: { getItem: key => values.get(key) ?? null,
        setItem: (key, value) => values.set(key, value), removeItem: key => values.delete(key) } },
    setTimeout(fn, delay) { const id = ++sequence; timers.set(id, { due: now + delay, fn }); return id; },
    clearTimeout: id => timers.delete(id), setInterval() { return ++sequence; }, clearInterval() {},
    fetch(url, options) {
      requests.push({ url, options });
      return fetchHook ? fetchHook(url, options) : Promise.resolve(response(200, {}));
    },
  };
  vm.runInNewContext(moduleBody(453), context);
  await namespace.Auth.init();
  vm.runInNewContext(moduleBody(457), context);
  namespace.Gateway.bindIntents = () => {};
  namespace.Gateway.connect();
  sockets[0].open();
  await flush();
  namespace.Gateway.ready = true;
  return { namespace, sockets, requests, events, values, timers, setAccount, storedSession,
    sessionHook: value => { sessionHook = value; }, fetchHook: value => { fetchHook = value; },
    signOutHook: value => { signOutHook = value; },
    async advance(ms) {
      const end = now + ms;
      await flush();
      for (;;) {
        const next = [...timers].filter(([, item]) => item.due <= end).sort((a, b) => a[1].due - b[1].due)[0];
        if (!next) break;
        timers.delete(next[0]); now = next[1].due; next[1].fn();
        await flush();
      }
      now = end;
      await flush();
    },
  };
}

test('account deletion closes the real socket, waits for server teardown and preserves the deletion token', async () => {
  const f = await fixture();
  f.fetchHook(async () => f.requests.length < 3
    ? response(409, { code: 'account_online', error: 'Đang ngắt kết nối.' }) : response(200, {}));
  const pending = f.namespace.Auth.deleteAccount({ matKhau: 'test-only' });
  assert.equal(f.namespace.Auth.deleteAccount({ matKhau: 'duplicate' }), pending);
  await flush();
  assert.equal(f.sockets[0].closes.length, 1);
  assert.equal(f.namespace.Gateway.connected, false);
  assert.equal(f.namespace.Gateway.ready, false);
  assert.equal(f.namespace.Gateway.connect(), false);
  assert.equal(f.storedSession().access_token, 'session-a');
  assert.equal(f.events.length, 0);
  f.sockets[0].onmessage({ data: JSON.stringify({ op: 'welcome', hasChar: false, selfId: 'late-player' }) });
  assert.equal(f.namespace.Gateway.ready, false, 'buffered packets cannot reactivate the closing account');
  f.sockets[0].finishClose();
  await f.advance(200);
  assert.equal((await pending).ok, true);
  assert.equal(f.requests.length, 3);
  assert(f.requests.every(({ options }) => options.headers.Authorization === 'Bearer session-a'));
  assert(f.requests.every(({ options }) => JSON.parse(options.body).matKhau === 'test-only'));
  assert.deepEqual(f.events, ['save-stop', ['save-clear', null], ['sign-out', 'local']]);
  assert.equal(f.values.has('pntt.guest.v1'), false);
  assert.equal(f.storedSession(), null);
  assert.equal(f.namespace.Auth.user, null);
  await f.advance(20000);
  assert.equal(f.sockets.length, 1, 'the deleted account cannot reconnect before the Done button reloads');
});

test('confirmation and guild/auction failures resume play without retry or local data loss', async () => {
  const f = await fixture();
  f.fetchHook(async () => response(409, { code: 'account_deletion_blocked', error: 'Rời bang trước.', can: 'matKhau' }));
  const reply = await f.namespace.Auth.deleteAccount({ daoHieu: 'wrong' });
  assert.equal(reply.ok, false);
  assert.equal(reply.can, 'matKhau');
  assert.equal(reply.error, 'Rời bang trước.');
  assert.equal(f.requests.length, 1);
  assert.equal(f.storedSession().access_token, 'session-a');
  assert.equal(f.values.has('pntt.guest.v1'), true);
  assert.equal(f.events.length, 0);
  assert.equal(f.sockets.length, 2);
  f.sockets[1].open();
  await flush();
  f.sockets[0].finishClose();
  assert.equal(f.namespace.Gateway.connected, true, 'a delayed close from the old socket cannot reset the resumed connection');
  assert.equal(f.namespace.Gateway.socket, f.sockets[1]);
  await f.advance(20000);
  assert.equal(f.requests.length, 1);
  assert.equal(f.sockets.length, 2);
});

test('pending server disconnect retries stop after five seconds and restore the session', async () => {
  const f = await fixture();
  f.fetchHook(async () => response(409, { code: 'account_online', error: 'Đang ngắt kết nối.' }));
  const pending = f.namespace.Auth.deleteAccount({ matKhau: 'test-only' });
  await f.advance(5000);
  const reply = await pending;
  assert.equal(reply.ok, false);
  assert.equal(reply.code, 'account_online');
  assert.equal(f.requests.length, 50);
  assert.equal(f.requests[0].options.signal.aborted, true);
  assert.equal(f.storedSession().access_token, 'session-a');
  assert.equal(f.events.length, 0);
  assert.equal(f.sockets.length, 2);
  await f.advance(20000);
  assert.equal(f.requests.length, 50);
});

test('a stalled deletion request times out and late success cannot clear the resumed session', async () => {
  const f = await fixture(), request = deferred();
  f.fetchHook(() => request.promise);
  const pending = f.namespace.Auth.deleteAccount({ matKhau: 'test-only' });
  await f.advance(5000);
  assert.equal((await pending).ok, false);
  assert.equal(f.sockets.length, 2);
  request.resolve(response(200, {}));
  await flush();
  assert.equal(f.events.length, 0);
  assert.equal(f.storedSession().access_token, 'session-a');
});

test('switching accounts while loading the deletion session cannot delete either account', async () => {
  const f = await fixture(), session = deferred(), original = f.storedSession();
  f.sessionHook(() => session.promise);
  const pending = f.namespace.Auth.deleteAccount({ matKhau: 'test-only' });
  f.setAccount('account-b', 'session-b', 'guest-b');
  session.resolve({ data: { session: original } });
  assert.equal((await pending).code, 'account_changed');
  assert.equal(f.requests.length, 0);
  assert.equal(f.sockets[0].closes.length, 0);
  assert.equal(f.storedSession().access_token, 'session-b');
});

for (const accountId of ['account-a', 'account-b']) {
  test(`a successful old deletion preserves a switched ${accountId === 'account-a' ? 'same-account token' : 'account'}`, async () => {
    const f = await fixture(), request = deferred();
    f.fetchHook(() => request.promise);
    const pending = f.namespace.Auth.deleteAccount({ matKhau: 'test-only' });
    await flush();
    f.setAccount(accountId, 'session-b', 'guest-b');
    request.resolve(response(200, {}));
    assert.equal((await pending).ok, true);
    assert.equal(f.events.length, 0);
    assert.equal(f.storedSession().access_token, 'session-b');
    assert.equal(f.namespace.Auth.user.id, accountId);
    assert.equal(f.values.has('pntt.guest.v1'), true);
    assert.equal(f.sockets.length, 2);
  });
}

test('network failure releases the pause and permits another deletion attempt', async () => {
  const f = await fixture();
  f.fetchHook(() => Promise.reject(new Error('Mạng tạm ngắt.')));
  const reply = await f.namespace.Auth.deleteAccount({ matKhau: 'test-only' });
  assert.equal(reply.ok, false);
  assert.equal(reply.error, 'Mạng tạm ngắt.');
  assert.equal(f.sockets.length, 2);
  assert.equal(f.namespace.Auth._deletePending, null);
  f.fetchHook(async () => response(200, {}));
  assert.equal((await f.namespace.Auth.deleteAccount({ matKhau: 'test-only' })).ok, true);
  assert.equal(f.requests.length, 2);
});

test('a new login during local sign-out cannot be cleared by the deletion completion', async () => {
  const f = await fixture(), signOut = deferred();
  f.signOutHook(() => signOut.promise);
  const pending = f.namespace.Auth.deleteAccount({ matKhau: 'test-only' });
  await flush();
  f.setAccount('account-b', 'session-b', 'guest-b');
  signOut.resolve({});
  assert.equal((await pending).ok, true);
  assert.equal(f.namespace.Auth.user.id, 'account-b');
  assert.equal(f.storedSession().access_token, 'session-b');
  assert.equal(f.sockets.length, 2);
});

test('pausing clears queued reconnects and blocks an in-flight hello', async () => {
  const f = await fixture();
  f.sockets[0].finishClose();
  const pause = f.namespace.Gateway.pauseForAccountDeletion();
  await f.advance(20000);
  assert.equal(f.sockets.length, 1);
  assert.equal(f.namespace.Gateway.resumeAfterAccountDeletion({}), false);
  assert.equal(f.namespace.Gateway.resumeAfterAccountDeletion(pause), true);
  assert.equal(f.sockets.length, 2);
  const session = deferred();
  f.sessionHook(() => session.promise);
  f.sockets[1].open();
  f.namespace.Gateway.pauseForAccountDeletion();
  session.resolve({ data: { session: f.storedSession() } });
  await flush();
  assert.equal(f.sockets[1].sent.length, 0);
  f.sockets[1].finishClose();
  await f.advance(20000);
  assert.equal(f.sockets.length, 2);
});
