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

function marketModule(file, number) {
  const content = fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8');
  const start = content.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1, `real market module #${number} must exist`);
  const end = content.indexOf('\n} catch (err)', start);
  assert.notEqual(end, -1);
  const block = content.slice(start, end);
  return block.slice(block.indexOf('!function'));
}

// Run the complete shipped Market and MarketUI modules: extracting only the
// request wrapper above cannot catch a hidden expired row or a wrong tab count.
function marketUiFixture(tab = 'dang') {
  class Element {
    constructor(tag) {
      this.tagName = tag; this.children = []; this.listeners = {}; this.dataset = {};
      this.attributes = {}; this.className = ''; this._text = ''; this.disabled = false;
      this.scrollWidth = 0; this.clientWidth = 0; this.scrollLeft = 0;
      this.classList = {
        contains: (name) => this.className.split(/\s+/).includes(name),
        add: (...names) => { this.className = [...new Set(this.className.split(/\s+/).filter(Boolean).concat(names))].join(' '); },
        remove: (...names) => { this.className = this.className.split(/\s+/).filter((name) => !names.includes(name)).join(' '); },
        toggle: (name, force) => {
          const present = force === undefined ? !this.classList.contains(name) : !!force;
          this.classList[present ? 'add' : 'remove'](name); return present;
        },
      };
    }
    set textContent(value) { this._text = String(value); for (const child of this.children) child.parent = null; this.children = []; }
    get textContent() { return this._text + this.children.map((child) => child.textContent).join(''); }
    set innerHTML(value) { this.textContent = value; }
    get innerHTML() { return this.textContent; }
    get firstChild() { return this.children[0] || null; }
    get lastChild() { return this.children.at(-1) || null; }
    get isConnected() { return this.root || Boolean(this.parent?.isConnected); }
    appendChild(child) { child.parent = this; this.children.push(child); return child; }
    addEventListener(type, callback) { (this.listeners[type] ||= []).push(callback); }
    setAttribute(name, value) { this.attributes[name] = String(value); }
    focus() {}
    getContext() { return {}; }
    remove() { if (this.parent) this.parent.children = this.parent.children.filter((child) => child !== this); this.parent = null; }
    emit(type) { for (const callback of this.listeners[type] || []) callback({ target: this, currentTarget: this }); }
    click() { if (!this.disabled) this.emit('click'); }
    querySelectorAll(selector) {
      const found = [];
      const data = selector.match(/^\[data-([^=]+)="([^"]+)"\]$/);
      const matches = (node) => data ? node.dataset[data[1]] === data[2]
        : selector.startsWith('.') ? selector.slice(1).split('.').every((name) => node.classList.contains(name))
          : node.tagName === selector;
      const walk = (node) => { for (const child of node.children) { if (matches(child)) found.push(child); walk(child); } };
      walk(this); return found;
    }
    querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  }
  const sent = [];
  const body = new Element('body'); body.root = true;
  const item = { id: 'linh_ngu', name: 'Linh Ngư', type: 'duoc_lieu', grade: 'Linh phẩm' };
  const ns = {
    Auth: { user: { id: 'account-a' } }, ITEMS: { linh_ngu: item },
    Progress: { stones: 1000 },
    Inventory: {
      list: () => [{ def: item, n: 2 }], count: () => 2, tradableCount: () => 2,
      canTrade: (_id, qty) => qty <= 2, effectLines: () => [],
    },
    HUD: { openDialog(_title, _text, options) {
      const root = new Element('div'); body.appendChild(root);
      const box = new Element('div'); root.appendChild(box); options.content(box, root);
    } },
  };
  const context = vm.createContext({ __ns_: ns, Math, Date,
    document: { createElement: (tag) => new Element(tag), contains: (node) => node.isConnected, body },
    window: { matchMedia: () => ({ matches: false }) },
    setTimeout: () => 1, clearTimeout() {},
  });
  vm.runInContext(marketModule('03_cultivation_and_game_systems.js', 72), context);
  vm.runInContext(marketModule('07_cutscenes_and_dao_animations.js', 468), context);
  ns.MarketUI._tab = tab; ns.MarketUI._nhom = 'vat-pham';
  ns.MarketUI.open(null, { cmd(name, payload, callback) { sent.push({ name, payload, callback }); } });
  return { ns, sent, body, ctx: ns.MarketUI._ctx,
    take(name) { const request = sent.shift(); assert.equal(request?.name, name); return request; } };
}

function ownMarketPacket(active = 1) {
  const now = 2_000_000_000_000;
  const row = (id, expiresAt, qty = 1) => ({ id, itemId: 'linh_ngu', qty, price: 101,
    sellerId: 'account-a', sellerName: 'Người bán', mine: true, expiresAt });
  return { ok: true, bayGio: now, nextRequestSeq: 1, dangTreo: active,
    hang: [row('expired-a', now - 2, 6000), row('expired-b', now - 1, 6000),
      ...Array.from({ length: active }, (_, i) => row(`active-${i}`, now + 60_000))],
    cho: { stones: 0, items: [['linh_ngu', 12000]] } };
}

test('real market UI lists both expired stacks with separate withdraw actions and only the active count', () => {
  const f = marketUiFixture();
  f.take('market.cuatoi').callback(ownMarketPacket());
  assert.equal(f.ctx.tabs.querySelector('[data-tab="dang"]').textContent, 'Đang bán 1/10');
  const rows = f.ctx.body.querySelectorAll('.market-row');
  assert.equal(rows.length, 3);
  assert.match(rows[0].textContent, /Hết hạn/);
  assert.match(rows[1].textContent, /Hết hạn/);
  for (const [index, id] of ['expired-a', 'expired-b'].entries()) {
    rows[index].click();
    const detail = f.ctx.root.querySelector('.market-detail');
    const withdraw = detail.querySelectorAll('button').find((button) => button.textContent === 'Rút về');
    assert.ok(withdraw, 'each expired own row must expose its existing withdrawal path');
    assert.equal(withdraw.disabled, false);
    withdraw.click();
    f.take('market.cuatoi').callback({ ok: true, nextRequestSeq: 1 });
    const request = f.take('market.rut');
    assert.equal(request.payload.listingId, id);
    assert.equal(request.payload.requestSeq, 1);
    assert.equal(typeof request.payload.requestId, 'string');
    request.callback({ ok: false, why: 'Túi đã đầy.' });
    assert.equal(withdraw.disabled, false, 'a rejected withdrawal stays available for a later retry');
    assert.match(detail.textContent, /Túi đã đầy/);
  }
});

test('both sell-tab query paths use the active server count so expired returns do not block the tenth listing', () => {
  for (const refresh of [false, true]) {
    const f = marketUiFixture('ban');
    f.take('market.cuatoi').callback(ownMarketPacket(9));
    if (refresh) {
      f.ctx.daDo = true; f.ctx.dangTreo = null;
      f.ns.MarketUI.refresh();
      f.take('market.cuatoi').callback(ownMarketPacket(9));
    }
    assert.equal(f.ctx.dangTreo, 9);
    assert.equal(f.ctx.tabs.querySelector('[data-tab="dang"]').textContent, 'Đang bán 9/10');
    f.ctx.body.querySelector('.forge-slot').click();
    const detail = f.ctx.root.querySelector('.market-detail');
    const price = detail.querySelectorAll('input').find((input) => input.type === 'text');
    price.value = '100'; price.emit('input');
    const post = detail.querySelectorAll('button').find((button) => button.textContent === 'Đăng Bán');
    assert.ok(post);
    assert.equal(post.disabled, false, 'eleven rows with only nine active listings still allow a post');
  }
});

test('legacy or invalid market counts fall back to validated nonexpired owned rows while zero remains authoritative', () => {
  for (const count of [undefined, -1, 1.5, '3', 0]) {
    const f = marketUiFixture();
    const packet = ownMarketPacket();
    packet.dangTreo = count;
    f.take('market.cuatoi').callback(packet);
    const expected = count === 0 ? 0 : 1;
    assert.equal(f.ctx.dangTreo, expected);
    assert.equal(f.ctx.tabs.querySelector('[data-tab="dang"]').textContent, `Đang bán ${expected}/10`);
  }
});
