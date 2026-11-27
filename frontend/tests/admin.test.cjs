const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');
const ts = require('typescript');

function fixture(fetch) {
  const source = fs.readFileSync(path.join(__dirname, '../src/admin/adminApi.ts'), 'utf8');
  const compiled = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;
  const exports = {};
  vm.runInNewContext(compiled, { exports, fetch, AbortSignal, DOMException, Blob, URL, setTimeout });
  return exports;
}

test('admin API uses an isolated bearer credential and never a player cookie', async () => {
  const calls = [];
  const { createAdminApi } = fixture(async (...args) => { calls.push(args); return { ok: true, status: 200, json: async () => ({ accounts: 2 }) }; });
  const api = createAdminApi(() => 'fixture-admin-secret', () => {});
  assert.equal((await api('overview')).accounts, 2);
  assert.equal(calls[0][0], '/api/admin/overview');
  assert.equal(calls[0][1].headers.Authorization, 'Bearer fixture-admin-secret');
  assert.equal(calls[0][1].credentials, 'omit');
  assert.equal(calls[0][1].redirect, 'error');
  assert.equal(calls[0][1].cache, 'no-store');
  await api('characters/fixture', { action: 'heal' });
  assert.equal(calls[1][1].method, 'POST');
  assert.equal(JSON.parse(calls[1][1].body).action, 'heal');
  await api('giftcodes/TAN_THU', undefined, 'DELETE');
  assert.equal(calls[2][0], '/api/admin/giftcodes/TAN_THU');
  assert.equal(calls[2][1].method, 'DELETE');
});

test('rejected admin token expires the current session', async () => {
  let expired = 0;
  const { createAdminApi } = fixture(async () => ({ ok: false, status: 401, json: async () => ({ error: 'Khóa không hợp lệ' }) }));
  await assert.rejects(createAdminApi(() => 'invalid', () => expired++)('overview'), /Khóa không hợp lệ/);
  assert.equal(expired, 1);
});

test('an old request cannot revive a session after logout', async () => {
  let resolve;
  let token = 'original';
  const { createAdminApi } = fixture(() => new Promise(done => { resolve = done; }));
  const pending = createAdminApi(() => token, () => {})('overview');
  token = '';
  resolve({ ok: true, status: 200, json: async () => ({ accounts: 99 }) });
  await assert.rejects(pending, { name: 'AbortError' });
});

test('logout while decoding a response cannot restore an old session', async () => {
  let resolve;
  let begin;
  const decoding = new Promise(done => { begin = done; });
  let token = 'original';
  const { createAdminApi } = fixture(async () => ({ ok: true, status: 200, json: () => new Promise(done => { resolve = done; begin(); }) }));
  const pending = createAdminApi(() => token, () => {})('overview');
  await decoding;
  token = '';
  resolve({ accounts: 99 });
  await assert.rejects(pending, { name: 'AbortError' });
});

test('admin requests reject external URLs and path traversal before any request', async () => {
  let calls = 0;
  const { createAdminApi } = fixture(async () => { calls++; });
  const api = createAdminApi(() => 'secret', () => {});
  for (const endpoint of ['https://invalid.test', '../accounts', '/overview', 'giftcodes/../overview']) {
    await assert.rejects(api(endpoint), /Đường dẫn/);
  }
  assert.equal(calls, 0);
});

test('CSV export escapes quotes, formulas and spreadsheet injection through whitespace', () => {
  const { csvContent } = fixture();
  const csv = csvContent([['Name', 'Value'], ['=HYPERLINK("bad")', '+2'], ['  @SUM(A1)', 'normal,"text"']]);
  assert.equal(csv[0], '\uFEFF');
  assert.match(csv, /"'=HYPERLINK\(""bad""\)"/);
  assert.match(csv, /"'\+2"/);
  assert.match(csv, /"'  @SUM\(A1\)"/);
  assert.match(csv, /"normal,""text"""/);
});
