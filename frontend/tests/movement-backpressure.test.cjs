const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function fixture() {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/07_cutscenes_and_dao_animations.js'), 'utf8');
  const sendStart = source.indexOf('    var transportStats = n.transportStats =');
  const sendEnd = source.indexOf('\n    function me(', sendStart);
  const updateStart = source.indexOf('n.update = function (o, i)', source.indexOf('// Module #457:'));
  const updateEnd = source.indexOf('\n    var un =', updateStart);
  assert.ok(sendStart > 0 && sendEnd > sendStart && updateStart > 0 && updateEnd > updateStart);
  const sent = [];
  const socket = { readyState: 1, bufferedAmount: 0, send(packet) { sent.push(JSON.parse(packet)); } };
  const gateway = { connected: true, socket, remotes: {} };
  const player = { x: 10, y: 20, dir: 1, state: 'run' };
  const context = {
    n: gateway, e: { SceneWorld: { player, enemies: [] }, Net: { netTickHz: 10 } },
    Z: true, a: 160, t: 160, l() {}, nn: [], tn: [], ne: {}, g() {},
    B: { x: -1, y: -1, dir: -1, state: '', pose: '', fly: -1, fishing: -1 },
    N: 0, O: 0, L: [], P: true, M: 1, Date, performance: { now: () => 1000 },
  };
  vm.runInNewContext(source.slice(sendStart, sendEnd) + '\n' + source.slice(updateStart, updateEnd), context);
  return { gateway, player, socket, sent, context, tick: () => gateway.update(0.11, player), send: packet => context.fe(packet) };
}

test('a congested socket coalesces movement at the producer without consuming sequences or prediction samples', () => {
  const f = fixture();
  f.socket.bufferedAmount = 65536;
  for (let index = 0; index < 1000; index++) {
    f.player.x = index + 10;
    f.tick();
  }
  assert.equal(f.sent.length, 0);
  assert.equal(f.context.O, 0);
  assert.equal(f.context.L.length, 0);
  assert.equal(f.context.B.x, -1);
  assert.equal(f.gateway.transportStats.movementDeferred, 1000);
  assert.equal(f.gateway.transportStats.maxBufferedBytes, 65536);

  f.socket.bufferedAmount = 0;
  f.tick();
  assert.equal(f.sent.length, 1);
  assert.deepEqual([f.sent[0].seq, f.sent[0].x, f.sent[0].ep], [1, 1009, 1]);
  assert.equal(f.context.L.length, 1);
  f.tick();
  assert.equal(f.sent.length, 1, 'stationary players do not replay skipped positions');
});

test('backpressure never defers economic, combat, chat or handshake messages', () => {
  const f = fixture();
  f.socket.bufferedAmount = 1024 * 1024;
  for (const op of ['cmd', 'skill', 'attack', 'chat', 'party', 'formation', 'hello', 'ping']) {
    assert.equal(f.send({ op, requestId: op }), true);
  }
  assert.equal(f.sent.length, 8);
  assert.equal(f.gateway.transportStats.movementDeferred, 0);
});

test('resuming a changed map only sends the current epoch and latest position', () => {
  const f = fixture();
  f.socket.bufferedAmount = 65536;
  f.tick();
  f.context.M = 2;
  f.player.x = 300;
  f.socket.bufferedAmount = 0;
  f.tick();
  assert.deepEqual(f.sent.map(packet => [packet.ep, packet.x, packet.seq]), [[2, 300, 1]]);
});

test('closed and closing-race sockets never advance the producer sent sample', () => {
  const f = fixture();
  f.socket.readyState = 3;
  f.tick();
  assert.equal(f.context.O, 0);
  f.socket.readyState = 1;
  f.socket.send = () => { throw new Error('socket closed during send'); };
  assert.doesNotThrow(f.tick);
  assert.equal(f.context.O, 0);
  assert.equal(f.context.B.x, -1);
});
