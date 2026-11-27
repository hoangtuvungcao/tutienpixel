const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

const source = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');
function functionSource(name) {
  const start = source.indexOf(`n.${name} = function (`);
  assert.notEqual(start, -1, `${name} must remain wired into Gateway`);
  let end = source.indexOf('{', start);
  let depth = 0;
  for (; end < source.length; end++) {
    if (source[end] === '{') depth++;
    if (source[end] === '}' && --depth === 0) break;
  }
  assert.equal(depth, 0);
  return source.slice(start, end + 1) + ';';
}
function fixture() {
  const sent = [];
  const auth = { user: { id: 'account-a' } };
  const gateway = { selfId: 'player-a', mapId: 'tan_vien', socket: {}, formationSupported: () => true };
  let online = true;
  const globals = { e: { Auth: auth, Formations: { PROTOCOL: 1, AIM: { POINT: 'point' },
    defOf(id) { return ['tu_linh', 'liet_hoa'].includes(id) ? { id, aim: id === 'tu_linh' ? 'self' : 'point' } : null; } } },
    n: gateway, M: 1, $e: 0,
    fe(message) { if (!online) return false; sent.push(message); return true; } };
  vm.runInNewContext(functionSource('formationRequestResult') + functionSource('formationBegin'), globals);
  return { sent, auth, gateway, globals,
    send(id = 'tu_linh', budget = 15, point) { return gateway.formationBegin(id, budget, point); },
    reply(fields) { gateway.formationRequestResult({ ep: globals.M, protocol: 1, act: 'deny', ...fields }); },
    online(value) { online = value; } };
}

function dispatcherFixture() {
  const f = fixture(), namespace = f.globals.e;
  const start = source.indexOf('!function (n) {', source.indexOf('// Module #456: FormationState'));
  const end = source.indexOf('}(__ns_);', start) + '}(__ns_);'.length;
  assert(start >= 0 && end > start);
  vm.runInNewContext(source.slice(start, end), { __ns_: namespace });
  f.gateway.mapEpoch = 1;
  f.gateway.formation = namespace.FormationState.reset(namespace.FormationState.create(), true, 1);
  const routeStart = source.indexOf('case "formation": return function (t)');
  const routeEnd = source.indexOf('case "hon":', routeStart);
  assert(routeStart >= 0 && routeEnd > routeStart);
  vm.runInNewContext('function dispatch(t) { switch (t.op) {' + source.slice(routeStart, routeEnd) + '} }', f.globals);
  f.field = { formationId: 'frm-confirmed', ownerId: 'player-a', defId: 'tu_linh',
    x: 100, y: 200, hp: 100, hpMax: 100, revision: 7, durationMs: 30000, remainingMs: 20000 };
  f.receive = fields => f.globals.dispatch({ op: 'formation', protocol: 1, ep: f.globals.M, ...fields });
  f.snapshot = () => f.receive({ act: 'state', revision: f.field.revision, formations: [f.field] });
  f.active = requestId => ({ act: 'active', roomRevision: 7, ...f.field, requestId });
  return f;
}

test('formation timeouts and persistence-pending replies retain the original request for manual retry', () => {
  const f = fixture();
  const requestId = f.send();
  assert.equal(f.sent.length, 1);
  assert.equal(f.send(), requestId, 'missing ACK cannot create another paid activation');
  for (const reply of [{ pending: true }, { retryable: true }, { applied: true, pending: true, retryable: true }]) {
    f.reply({ requestId, why: 'persistence_pending', ...reply });
    const count = f.sent.length;
    assert.equal(f.send(), requestId);
    assert.equal(f.sent.length, count + 1, 'only explicit retries may send');
  }
});

test('confirmed activation and definitive denial release only their own request', () => {
  const f = fixture();
  const first = f.send();
  f.reply({ act: 'active', ownerId: 'player-a', requestId: first });
  const second = f.send();
  assert.notEqual(second, first);
  f.reply({ requestId: second, why: 'already_applied', applied: true });
  assert.notEqual(f.send(), second);
});

test('intent identity uses normalized placement, budget and formation without changing caller input', () => {
  const f = fixture();
  const point = { x: 20.3, y: 30.4 };
  const first = f.send('liet_hoa', 15, point);
  assert.equal(f.send('liet_hoa', 15, { x: 20.2, y: 30.1 }), first);
  assert.notEqual(f.send('liet_hoa', 15, { x: 22, y: 30 }), first);
  assert.notEqual(f.send('liet_hoa', 16, point), first);
  assert.notEqual(f.send(), first);
  assert.deepEqual(point, { x: 20.3, y: 30.4 });
  assert.equal(f.sent[0].aimX, 20);
  assert.equal(f.sent[0].aimY, 30);
});

test('send failure retains an intent and never retries automatically', () => {
  const f = fixture();
  const first = f.send();
  f.online(false);
  assert.equal(f.send(), null);
  assert.equal(f.sent.length, 1);
  f.online(true);
  assert.equal(f.send(), first);
  assert.notEqual(f.sent[0], f.sent[1], 'each transport send receives its own clone');
});

test('stale responses cannot release a newer intent or another owner', () => {
  const f = fixture();
  const old = f.send();
  f.reply({ requestId: old, why: 'cooldown' });
  const next = f.send();
  f.reply({ requestId: old, act: 'active', ownerId: 'player-a' });
  f.reply({ requestId: next, act: 'active', ownerId: 'someone-else' });
  f.reply({ requestId: next, act: 'active', ownerId: 'player-a', ep: 2 });
  f.reply({ requestId: next, why: 'cooldown', protocol: 99 });
  f.reply({ why: 'cooldown' });
  assert.equal(f.send(), next);
});

test('socket, account, map and epoch changes discard the previous transport scope', () => {
  const f = fixture();
  let old = f.send();
  for (const change of [() => { f.gateway.socket = {}; }, () => { f.auth.user.id = 'account-b'; },
    () => { f.gateway.mapId = 'thanh_truc_lam'; }, () => { f.globals.M++; }]) {
    change();
    const next = f.send();
    assert.notEqual(next, old);
    f.reply({ requestId: old, act: 'active', ownerId: 'player-a' });
    assert.equal(f.send(), next);
    old = next;
  }
});

test('invalid and unauthenticated formation attempts cannot send', () => {
  const f = fixture();
  for (const point of [null, { x: NaN, y: 30 }, { x: '20', y: 30 }, { x: 20, y: Infinity }]) {
    assert.equal(f.send('liet_hoa', 15, point), null);
  }
  assert.equal(f.send('unknown'), null);
  f.auth.user = null;
  assert.equal(f.send(), null);
  assert.equal(f.sent.length, 0);
});

test('a replayed activation confirms its request after a snapshot without replaying entity or UI effects', () => {
  const f = dispatcherFixture();
  const requestId = f.send();
  const uiPackets = [];
  f.globals.e.FormationUI = { onPacket(packet) { uiPackets.push(packet.act); } };
  f.snapshot();
  const entity = f.gateway.formation.active[f.field.formationId];
  f.receive(f.active(requestId));
  assert.equal(f.gateway.formation.active[f.field.formationId], entity);
  assert.deepEqual(uiPackets, ['state'], 'ACK recovery cannot replay formation animation');
  f.receive({ act: 'end', formationId: f.field.formationId, ownerId: f.field.ownerId,
    revision: 8, roomRevision: 8, why: 'expired' });
  assert.notEqual(f.send(), requestId, 'next intended activation must receive a fresh request');
});

test('a replayed activation may confirm against a newer canonical entity without changing it', () => {
  const f = dispatcherFixture();
  const requestId = f.send();
  f.field.revision = 8;
  f.snapshot();
  const entity = f.gateway.formation.active[f.field.formationId];
  f.receive({ ...f.active(requestId), revision: 7, roomRevision: 9 });
  assert.notEqual(f.send(), requestId);
  assert.equal(f.gateway.formation.active[f.field.formationId], entity);
  assert.equal(entity.revision, 8);
  assert.equal(f.gateway.formation.revision, 8, 'confirmation cannot advance reducer room revision');
});

test('a rejected activation cannot confirm a request without a matching current authoritative field', () => {
  const cases = [
    { name: 'another owner in packet', packet: { ownerId: 'other-player' } },
    { name: 'another formation definition', packet: { defId: 'liet_hoa' } },
    { name: 'a newer entity than the canonical snapshot', packet: { revision: 8 } },
    { name: 'a malformed revision', packet: { revision: -1 } },
    { name: 'a nonnumeric revision', packet: { revision: '7' } },
    { name: 'a different protocol', packet: { protocol: 99 } },
    { name: 'a different epoch', packet: { ep: 2 } },
    { name: 'a different request', packet: { requestId: 'another-request' } },
    { name: 'another canonical owner', canonical: { ownerId: 'other-player' } },
    { name: 'another canonical definition', canonical: { defId: 'liet_hoa' } },
    { name: 'no current entity', remove: true },
    { name: 'an ended entity tombstone', end: true },
  ];
  for (const scenario of cases) {
    const f = dispatcherFixture();
    const requestId = f.send(), packet = f.active(requestId);
    if (scenario.canonical) Object.assign(f.field, scenario.canonical);
    f.snapshot();
    if (scenario.remove) delete f.gateway.formation.active[f.field.formationId];
    if (scenario.end) f.receive({ act: 'end', formationId: f.field.formationId, ownerId: f.field.ownerId,
      revision: 8, roomRevision: 8, why: 'expired' });
    f.receive({ ...packet, ...scenario.packet });
    assert.equal(f.send(), requestId, scenario.name);
  }
});

test('a paused field returns after a newer authoritative activation and stale packets cannot restore it', () => {
  const start = source.indexOf('!function (n) {', source.indexOf('// Module #456: FormationState'));
  const end = source.indexOf('}(__ns_);', start) + '}(__ns_);'.length;
  assert(start >= 0 && end > start);
  const namespace = { Formations: { PROTOCOL: 1,
    defOf(id) { return id === 'tu_linh' ? { coreHp: 100, durationMs: 30000 } : null; } } };
  vm.runInNewContext(source.slice(start, end), { __ns_: namespace });
  const reducer = namespace.FormationState;
  const state = reducer.reset(reducer.create(), true, 1);
  const field = { formationId: 'frm-recovered', ownerId: 'player-a', defId: 'tu_linh',
    x: 100, y: 200, hp: 100, hpMax: 100, revision: 7, durationMs: 30000, remainingMs: 20000 };
  const apply = packet => reducer.apply(state, { protocol: 1, ep: 1, ...packet }, 'player-a', 1, 1000);
  assert.equal(apply({ act: 'state', revision: 7, formations: [field] }).ok, true);
  assert.equal(apply({ act: 'state', revision: 7, formations: [] }).ok, true);
  assert.equal(reducer.list(state.active).length, 0, 'pending field must disappear');
  assert.equal(apply({ act: 'active', roomRevision: 7, ...field }).ok, false);
  assert.equal(apply({ act: 'active', roomRevision: 8, ...field }).ok, false,
    'room revision alone cannot bypass the removed entity revision');
  assert.equal(apply({ act: 'active', ...field, revision: 8, roomRevision: 8 }).ok, true);
  assert.equal(state.active[field.formationId].revision, 8);
  assert.equal(apply({ act: 'end', formationId: field.formationId, ownerId: field.ownerId,
    revision: 9, roomRevision: 9, why: 'expired' }).ok, true);
  assert.equal(apply({ act: 'active', ...field, revision: 8, roomRevision: 8 }).ok, false);
  assert.equal(reducer.list(state.active).length, 0, 'late activation cannot resurrect an ended field');
});
