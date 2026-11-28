const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const vm = require('node:vm');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/09_hud_and_modal_controllers.js'), 'utf8');
const start = source.indexOf('// Module #521:');
const body = source.slice(source.indexOf('!function', start), source.indexOf('\n} catch (err)', start));
const flush = () => new Promise((resolve) => setImmediate(resolve));

function fixture({ checked = true, online = true, configured = true } = {}) {
  const nodes = new Map();
  let focused, attempts = 0, complete, fail;
  const cleared = [];
  function node(selector) {
    if (!nodes.has(selector)) {
      const classes = new Set();
      nodes.set(selector, {
        textContent: selector === '#auth-guest' ? 'Chơi ngay không cần tài khoản' : '',
        value: '', checked: false, disabled: false, attributes: {}, listeners: {},
        classList: {
          add: (name) => classes.add(name),
          remove: (name) => classes.delete(name),
          contains: (name) => classes.has(name),
          toggle(name, force) { force ? classes.add(name) : classes.delete(name); },
        },
        setAttribute(name, value) { this.attributes[name] = value; },
        addEventListener(name, listener) { this.listeners[name] = listener; },
        focus() { focused = selector; },
      });
    }
    return nodes.get(selector);
  }
  const namespace = {
    Utils: { $: node },
    Net: { online, viError: (error) => error.message || String(error) },
    Gateway: { configured: () => configured },
    CloudSave: { clearLocal: (id) => cleared.push(id) },
    Auth: {
      user: null,
      signInGuest() {
        attempts++;
        return new Promise((resolve, reject) => { complete = resolve; fail = reject; });
      },
    },
  };
  vm.runInNewContext(body, {
    __ns_: namespace, window: {}, document: { addEventListener() {} },
    console: { warn() {} }, setTimeout() {},
  });
  namespace.AuthUI.init();
  node('#auth-terms').checked = checked;
  const shown = namespace.AuthUI.show();
  return { node, namespace, shown, cleared, focused: () => focused, attempts: () => attempts,
    complete: (result) => complete(result), fail: (error) => fail(error) };
}

test('guest entry requires consent and explains why entry is blocked', () => {
  const f = fixture({ checked: false });
  f.namespace.AuthUI.skip();
  assert.equal(f.attempts(), 0);
  assert.match(f.node('#auth-msg').textContent, /đồng ý Điều khoản/);
  assert.equal(f.focused(), '#auth-terms');
  assert.equal(f.node('#auth-gate').classList.contains('hidden'), false);
});

test('guest entry shows progress, submits once and continues after a session is issued', async () => {
  const f = fixture();
  f.namespace.AuthUI.skip();
  f.namespace.AuthUI.skip();
  assert.equal(f.attempts(), 1);
  assert.equal(f.node('#auth-guest').disabled, true);
  assert.equal(f.node('#auth-guest').textContent, 'Đang vào game…');
  assert.equal(f.node('#auth-gate').attributes['aria-busy'], 'true');
  assert.equal(f.node('#auth-gate').classList.contains('hidden'), false);
  f.namespace.Auth.user = { id: 'guest-session' };
  f.complete({ ok: true });
  assert.equal(await f.shown, true);
  assert.deepEqual(f.cleared, ['guest-session']);
  assert.equal(f.node('#auth-gate').classList.contains('hidden'), true);
});

for (const rejects of [false, true]) {
  test(`guest ${rejects ? 'network' : 'server'} failure stays visible and allows retry`, async () => {
    const f = fixture();
    f.namespace.AuthUI.skip();
    if (rejects) f.fail(new Error('Không kết nối được máy chủ.'));
    else f.complete({ ok: false, error: 'Máy chủ đang bảo trì.' });
    await flush();
    assert.match(f.node('#auth-msg').textContent, rejects ? /Không kết nối được máy chủ/ : /Máy chủ đang bảo trì/);
    assert.equal(f.node('#auth-gate').classList.contains('hidden'), false);
    assert.equal(f.node('#auth-gate').attributes['aria-busy'], 'false');
    assert.equal(f.node('#auth-guest').disabled, false);
    assert.equal(f.node('#auth-guest').textContent, 'Chơi ngay không cần tài khoản');
    assert.equal(f.cleared.length, 0);
    f.namespace.AuthUI.skip();
    assert.equal(f.attempts(), 2);
    f.complete({ ok: true });
    assert.equal(await f.shown, true);
  });
}

test('a configured server that is offline cannot enter a broken offline game', () => {
  const f = fixture({ online: false });
  f.namespace.AuthUI.skip();
  assert.equal(f.attempts(), 0);
  assert.match(f.node('#auth-msg').textContent, /Không kết nối được máy chủ game/);
  assert.equal(f.node('#auth-gate').classList.contains('hidden'), false);
});

test('the standalone offline mode still works when no game server is configured', async () => {
  const f = fixture({ online: false, configured: false });
  f.namespace.AuthUI.skip();
  assert.equal(await f.shown, false);
  assert.equal(f.attempts(), 0);
});
