const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');
const ts = require('typescript');

function authFixture(status, fetchOverride) {
  const values = new Map([['pntt_session_v1', JSON.stringify({ access_token: 'test-player-session', user: { id: 'test-user' } })]]);
  const window = {
    location: { origin: 'http://127.0.0.1:3001' },
    localStorage: {
      getItem: (key) => values.get(key) ?? null,
      setItem: (key, value) => values.set(key, value),
      removeItem: (key) => values.delete(key),
    },
  };
  const source = fs.readFileSync(path.join(__dirname, '../src/services/supabaseAuthClient.ts'), 'utf8');
  const compiled = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;
  const exports = {};
  vm.runInNewContext(compiled, {
    exports, window, console,
    fetch: fetchOverride || (async () => response(status, status === 200 ? { id: 'test-user' } : { error: 'invalid session' })),
  });
  exports.initializeSupabaseAuthClient();
  return {
    values,
    client: window.supabase.createClient(window.location.origin, 'public-key'),
    createClient: () => window.supabase.createClient(window.location.origin, 'public-key'),
    initialize: () => exports.initializeSupabaseAuthClient(),
  };
}

function response(status, data) {
  return { ok: status >= 200 && status < 300, status, json: async () => data };
}

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((done, fail) => { resolve = done; reject = fail; });
  return { promise, resolve, reject };
}

for (const method of ['getSession', 'refreshSession']) {
  for (const status of [401, 403]) {
    test(`${method} clears a server-rejected ${status} session`, async () => {
      const { client, values } = authFixture(status);
      const events = [];
      client.auth.onAuthStateChange((event) => events.push(event));
      const result = await client.auth[method]();
      assert.equal(result.data.session, null);
      assert.equal(values.has('pntt_session_v1'), false);
      assert.deepEqual(events, ['SIGNED_OUT']);
    });
  }
}

test('valid server-issued player session remains available', async () => {
  const { client } = authFixture(200);
  assert.equal((await client.auth.getSession()).data.session.access_token, 'test-player-session');
});

for (const method of ['getSession', 'refreshSession']) {
  for (const status of [200, 401, 403]) {
    test(`${method} cannot restore or emit stale auth events after sign-out (${status})`, async () => {
      const request = deferred();
      const { client, values, createClient } = authFixture(200, () => request.promise);
      const events = [];
      client.auth.onAuthStateChange((event) => events.push(event));
      const pending = client.auth[method]();
      // Clients with the same storage key must observe each other's auth intent.
      await createClient().auth.signOut();
      request.resolve(response(status, status === 200 ? { id: 'test-user' } : { error: 'expired' }));
      const result = await pending;
      assert.equal(result.data.session, null);
      assert.equal(values.has('pntt_session_v1'), false);
      assert.deepEqual(events, []);
    });
  }

  test(`${method} returns the signed-out state when an old validation fails on the network`, async () => {
    const request = deferred();
    const { client, values } = authFixture(200, () => request.promise);
    const pending = client.auth[method]();
    await client.auth.signOut();
    request.reject(new Error('fixture network failure'));
    assert.equal((await pending).data.session, null);
    assert.equal(values.has('pntt_session_v1'), false);
  });

  for (const status of [200, 401]) {
    test(`${method} cannot overwrite or clear an account switched during validation (${status})`, async () => {
      const request = deferred();
      const current = { access_token: 'new-fixture-session', user: { id: 'new-user' } };
      const { client, values } = authFixture(200, (url) => url.endsWith('/auth/v1/user')
        ? request.promise : Promise.resolve(response(200, { session: current })));
      const events = [];
      client.auth.onAuthStateChange((event) => events.push(event));
      const pending = client.auth[method]();
      await client.auth.signInWithPassword({ email: 'new-user@players.test', password: 'fixture-password' });
      request.resolve(response(status, status === 200 ? { id: 'test-user' } : { error: 'expired' }));
      const result = await pending;
      assert.equal(result.data.session.access_token, current.access_token);
      assert.equal(result.data.session.user.id, current.user.id);
      assert.equal(JSON.parse(values.get('pntt_session_v1')).user.id, current.user.id);
      assert.deepEqual(events, ['SIGNED_IN']);
    });
  }
}

test('auth revisions reject stale validation even when a later sign-in reuses a token', async () => {
  const request = deferred();
  const replacement = { access_token: 'test-player-session', user: { id: 'replacement-user' } };
  const { client, values } = authFixture(200, (url) => url.endsWith('/auth/v1/user')
    ? request.promise : Promise.resolve(response(200, { session: replacement })));
  const pending = client.auth.getSession();
  await client.auth.signOut();
  await client.auth.signInWithPassword({ email: 'replacement@players.test', password: 'fixture-password' });
  request.resolve(response(200, { id: 'test-user' }));
  assert.equal((await pending).data.session.user.id, 'replacement-user');
  assert.equal(JSON.parse(values.get('pntt_session_v1')).user.id, 'replacement-user');
});

for (const method of ['getSession', 'refreshSession']) {
  test(`${method} shares auth revisions with clients created after reinitialization`, async () => {
    const request = deferred();
    const replacement = { access_token: 'test-player-session', user: { id: 'replacement-user' } };
    const { client, values, createClient, initialize } = authFixture(200, (url) => url.endsWith('/auth/v1/user')
      ? request.promise : Promise.resolve(response(200, { session: replacement })));
    const events = [];
    client.auth.onAuthStateChange((event) => events.push(event));
    const pending = client.auth[method]();
    initialize();
    const replacementClient = createClient();
    await replacementClient.auth.signOut();
    await replacementClient.auth.signInWithPassword({ email: 'replacement@players.test', password: 'fixture-password' });
    request.resolve(response(200, { id: 'test-user' }));
    assert.equal((await pending).data.session.user.id, 'replacement-user');
    assert.equal(JSON.parse(values.get('pntt_session_v1')).user.id, 'replacement-user');
    assert.deepEqual(events, []);
  });
}

for (const method of ['signInWithPassword', 'signUp']) {
  test(`reinitializing the auth client cannot let an earlier ${method} undo sign-out`, async () => {
    const request = deferred();
    const { client, values, createClient, initialize } = authFixture(200, () => request.promise);
    const events = [];
    client.auth.onAuthStateChange((event) => events.push(event));
    const pending = client.auth[method]({ email: 'pending@players.test', password: 'fixture-password' });
    initialize();
    await createClient().auth.signOut();
    request.resolve(response(200, { session: { access_token: 'pending-fixture-session', user: { id: 'pending-user' } } }));
    const result = await pending;
    assert(result.error);
    assert.equal(result.data.session, null);
    assert.equal(values.has('pntt_session_v1'), false);
    assert.deepEqual(events, []);
  });
}

test('an existing client can cancel sign-in from a client created after reinitialization', async () => {
  const request = deferred();
  const { client, values, createClient, initialize } = authFixture(200, () => request.promise);
  initialize();
  const pending = createClient().auth.signInWithPassword({ email: 'pending@players.test', password: 'fixture-password' });
  await client.auth.signOut();
  request.resolve(response(200, { session: { access_token: 'pending-fixture-session', user: { id: 'pending-user' } } }));
  assert((await pending).error);
  assert.equal(values.has('pntt_session_v1'), false);
});

for (const method of ['signInWithPassword', 'signUp']) {
  test(`a pending ${method} cannot sign the user back in after sign-out`, async () => {
    const request = deferred();
    const { client, values } = authFixture(200, () => request.promise);
    const events = [];
    client.auth.onAuthStateChange((event) => events.push(event));
    const pending = client.auth[method]({ email: 'pending@players.test', password: 'fixture-password' });
    await client.auth.signOut();
    request.resolve(response(200, { session: { access_token: 'pending-fixture-session', user: { id: 'pending-user' } } }));
    const result = await pending;
    assert(result.error);
    assert.equal(result.data.session, null);
    assert.equal(values.has('pntt_session_v1'), false);
    assert.deepEqual(events, ['SIGNED_OUT']);
  });
}

test('out-of-order sign-in responses preserve the latest requested account', async () => {
  const first = deferred();
  const second = deferred();
  let requests = 0;
  const { client, values } = authFixture(200, () => (++requests === 1 ? first : second).promise);
  const older = client.auth.signInWithPassword({ email: 'older@players.test', password: 'fixture-password' });
  const newer = client.auth.signInWithPassword({ email: 'newer@players.test', password: 'fixture-password' });
  second.resolve(response(200, { session: { access_token: 'newer-fixture-session', user: { id: 'newer-user' } } }));
  assert.equal((await newer).data.user.id, 'newer-user');
  first.resolve(response(200, { session: { access_token: 'older-fixture-session', user: { id: 'older-user' } } }));
  assert((await older).error);
  assert.equal(JSON.parse(values.get('pntt_session_v1')).user.id, 'newer-user');
});

test('desktop blocks origin spoofing, redirects, webviews and executable external protocols', () => {
  let window;
  const opened = [];
  class BrowserWindow {
    constructor(options) {
      this.options = options;
      this.events = {};
      this.webContents = {
        setWindowOpenHandler: (handler) => { this.popup = handler; },
        on: (name, handler) => { this.events[name] = handler; },
        session: {
          setPermissionRequestHandler: (handler) => { this.permission = handler; },
          setPermissionCheckHandler: (handler) => { this.permissionCheck = handler; },
        },
      };
      window = this;
    }
    loadURL(url) { this.url = url; }
    static getAllWindows() { return []; }
  }
  const electron = {
    BrowserWindow,
    app: { whenReady: () => ({ then: (fn) => fn() }), on() {}, quit() {} },
    shell: { openExternal: (url) => { opened.push(url); return Promise.resolve(); } },
  };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../../desktop/main.cjs'), 'utf8'), {
    require: (name) => name === 'electron' ? electron : require(name),
    process: { env: { TUTIEN_SERVER_URL: 'https://game.example/?choi' }, platform: 'linux' },
    __dirname, URL,
  });
  assert.equal(window.options.webPreferences.sandbox, true);
  for (const url of ['javascript:alert(1)', 'file:///etc/passwd', 'data:text/html,x', 'https://game.example@evil.invalid/']) {
    assert.equal(window.popup({ url }).action, 'deny');
  }
  assert.deepEqual(opened, []);
  window.popup({ url: 'https://community.example/' });
  assert.deepEqual(opened, ['https://community.example/']);
  for (const eventName of ['will-navigate', 'will-redirect']) {
    for (const [url, blocked] of [['https://game.example/admin', false], ['https://game.example.evil.invalid/', true], ['https://evil.invalid/', true], ['file:///tmp/test', true], ['blob:https://game.example/untrusted', true], ['https://user:password@game.example/', true]]) {
      let prevented = false;
      window.events[eventName]({ preventDefault() { prevented = true; } }, url);
      assert.equal(prevented, blocked);
    }
  }
  let granted;
  window.permission(null, 'media', (value) => { granted = value; });
  assert.equal(granted, false);
  assert.equal(window.permissionCheck(), false);
});
