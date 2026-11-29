import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { loadConfigFromFile, preview } from 'vite';
import { DEFAULT_BACKEND, isPixelBackend, resolveBackendTarget } from '../tooling/backend-target.mjs';

const configFile = fileURLToPath(new URL('../vite.config.ts', import.meta.url));
const composeBackend = 'http://127.0.0.1:3101';

function stubHealth(t, healthyTargets = []) {
  const originalFetch = globalThis.fetch;
  const calls = [];
  globalThis.fetch = async (url) => {
    calls.push(url);
    if (!healthyTargets.includes(url.replace(/\/health$/, ''))) throw new Error('backend unavailable');
    return { ok: true, json: async () => ({ ok: true, service: 'tutienpixel-rust-server' }) };
  };
  t.after(() => { globalThis.fetch = originalFetch; });
  return calls;
}

function withoutBackendOverride(t) {
  const original = process.env.TUTIEN_BACKEND;
  delete process.env.TUTIEN_BACKEND;
  t.after(() => {
    if (original === undefined) delete process.env.TUTIEN_BACKEND;
    else process.env.TUTIEN_BACKEND = original;
  });
}

async function loadViteConfig(command, isPreview = false) {
  const result = await loadConfigFromFile({ command, mode: command === 'build' ? 'production' : 'development', isPreview }, configFile);
  assert.ok(result, 'Vite must load the actual configuration');
  return result.config;
}

test('explicit backend remains unchanged and skips discovery', async (t) => {
  const calls = stubHealth(t, [DEFAULT_BACKEND, composeBackend]);
  const configuredBackend = 'https://custom.example:9443/';
  assert.equal(await resolveBackendTarget({ configuredBackend }), configuredBackend);
  assert.deepEqual(calls, []);
});

test('local discovery prefers the standard Pixel backend and falls back when neither runs', async (t) => {
  const calls = stubHealth(t, [DEFAULT_BACKEND, composeBackend]);
  assert.equal(await resolveBackendTarget(), DEFAULT_BACKEND);
  assert.deepEqual(calls, [`${DEFAULT_BACKEND}/health`]);
  globalThis.fetch = async (url) => { calls.push(url); throw new Error('offline'); };
  calls.length = 0;
  assert.equal(await resolveBackendTarget(), DEFAULT_BACKEND);
  assert.deepEqual(calls, [`${DEFAULT_BACKEND}/health`, `${composeBackend}/health`]);
});

for (const isPreview of [false, true]) {
  test(`Vite ${isPreview ? 'preview' : 'development'} sends HTTP and WebSocket traffic to the available Compose backend`, async (t) => {
    withoutBackendOverride(t);
    const calls = stubHealth(t, [composeBackend]);
    const config = await loadViteConfig('serve', isPreview);
    const proxy = (isPreview ? config.preview : config.server).proxy;
    for (const route of ['/api', '/auth', '/rest']) assert.equal(proxy[route], composeBackend);
    assert.deepEqual(proxy['/ws'], { target: 'ws://127.0.0.1:3101', ws: true });
    const rootSocket = proxy['^/(?:\\?.*)?$'];
    assert.equal(rootSocket.target, 'ws://127.0.0.1:3101');
    assert.equal(rootSocket.ws, true);
    assert.equal(rootSocket.bypass({ headers: { upgrade: 'websocket' }, url: '/' }), undefined);
    assert.equal(rootSocket.bypass({ headers: { upgrade: 'WebSocket' }, url: '/?choi' }), undefined);
    assert.equal(rootSocket.bypass({ headers: {}, url: '/?choi' }), '/?choi');
    assert.equal(rootSocket.bypass({ headers: { upgrade: 'websocket', 'sec-websocket-protocol': 'vite-hmr' }, url: '/?token=dev' }), '/?token=dev');
    assert.deepEqual(calls, [`${DEFAULT_BACKEND}/health`, `${composeBackend}/health`]);
  });
}

test('production builds do not discover local backends', async (t) => {
  withoutBackendOverride(t);
  const calls = stubHealth(t, [composeBackend]);
  const config = await loadViteConfig('build');
  assert.equal(config.server.proxy['/auth'], DEFAULT_BACKEND);
  assert.equal(config.preview.proxy['/auth'], DEFAULT_BACKEND);
  assert.deepEqual(calls, []);
});

test('health discovery validates the Pixel service and times out stalled response bodies', async (t) => {
  const server = http.createServer((request, response) => {
    response.setHeader('Content-Type', 'application/json');
    if (request.url === '/pixel/health') response.end(JSON.stringify({ ok: true, service: 'tutienpixel-rust-server' }));
    else if (request.url === '/other/health') response.end(JSON.stringify({ ok: true, service: 'another-server' }));
    else if (request.url === '/invalid/health') response.end('not JSON');
    else if (request.url === '/stalled/health') { response.writeHead(200); response.flushHeaders(); }
    else { response.statusCode = 503; response.end('{}'); }
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  t.after(() => {
    server.closeAllConnections();
    return new Promise((resolve) => server.close(resolve));
  });
  const base = `http://127.0.0.1:${server.address().port}`;
  assert.equal(await isPixelBackend(`${base}/pixel`), true);
  for (const route of ['other', 'invalid', 'unavailable', 'stalled']) {
    assert.equal(await isPixelBackend(`${base}/${route}`, 100), false, route);
  }
});

test('real Vite preview serves the local page and upgrades the root game WebSocket', async (t) => {
  withoutBackendOverride(t);
  const fixture = fs.mkdtempSync(path.join(os.tmpdir(), 'pixel-preview-proxy-'));
  t.after(() => fs.rmSync(fixture, { recursive: true, force: true }));
  fs.writeFileSync(path.join(fixture, 'index.html'), '<!doctype html><title>Local Pixel preview</title>');
  const upgrades = [];
  const backendRequests = [];
  const backendSockets = new Set();
  const backend = http.createServer((request, response) => {
    backendRequests.push(request.url);
    response.writeHead(502).end('The frontend page must stay local');
  });
  backend.on('connection', (socket) => {
    backendSockets.add(socket);
    socket.on('close', () => backendSockets.delete(socket));
  });
  backend.on('upgrade', (request, socket) => {
    upgrades.push(request.url);
    const accept = createHash('sha1').update(request.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
    socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`);
  });
  await new Promise((resolve) => backend.listen(0, '127.0.0.1', resolve));
  t.after(() => {
    for (const socket of backendSockets) socket.destroy();
    return new Promise((resolve) => backend.close(resolve));
  });
  process.env.TUTIEN_BACKEND = `http://127.0.0.1:${backend.address().port}`;
  const frontend = await preview({
    configFile,
    root: fileURLToPath(new URL('..', import.meta.url)),
    build: { outDir: fixture },
    preview: { host: '127.0.0.1', port: 0, strictPort: true, open: false },
    logLevel: 'silent'
  });
  t.after(() => frontend.close());
  const origin = `http://127.0.0.1:${frontend.httpServer.address().port}`;
  for (const pathname of ['/', '/?choi']) {
    const page = await fetch(origin + pathname);
    assert.equal(page.status, 200);
    assert.match(await page.text(), /Local Pixel preview/);
    await new Promise((resolve, reject) => {
      const request = http.request(origin + pathname, {
        headers: {
          Connection: 'Upgrade', Upgrade: 'websocket',
          'Sec-WebSocket-Version': '13', 'Sec-WebSocket-Key': Buffer.alloc(16, 1).toString('base64')
        }
      });
      request.setTimeout(2000, () => request.destroy(new Error('Root WebSocket upgrade timed out')));
      request.on('error', reject);
      request.on('response', (response) => { response.resume(); reject(new Error(`Expected root upgrade, received ${response.statusCode}`)); });
      request.on('upgrade', (response, socket) => {
        socket.destroy();
        assert.equal(response.statusCode, 101);
        resolve();
      });
      request.end();
    });
  }
  assert.deepEqual(upgrades, ['/', '/?choi']);
  assert.deepEqual(backendRequests, [], 'normal HTTP root requests must not reach the backend');
});
