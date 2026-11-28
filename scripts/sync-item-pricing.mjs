import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { readFile, rename, unlink, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import ts from '../frontend/node_modules/typescript/lib/typescript.js';

// Only the public catalog/pricing initializers are evaluated in an isolated VM.
// No browser startup, credentials, remote APIs, timers or player saves are used.
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const entryUrl = 'https://tutien2d.online/';
const dataPath = path.join(root, 'database.sql');
const write = process.argv.includes('--write');
assert(process.argv.slice(2).every((arg) => arg === '--write'), 'Usage: node scripts/sync-item-pricing.mjs [--write]');
const digest = (value) => createHash('sha256').update(value).digest('hex');
const initialSql = await readFile(dataPath, 'utf8');
function seedDocument(key, sql = initialSql) {
  const parts = sql.split(`$pixel_seed_${key}$`);
  assert.equal(parts.length, 3, `Expected exactly one SQL seed document for ${key}`);
  return JSON.parse(parts[1]);
}
function replaceSeedDocument(sql, key, value) {
  const tag = `$pixel_seed_${key}$`;
  const parts = sql.split(tag);
  assert.equal(parts.length, 3, `Expected exactly one SQL seed document for ${key}`);
  const payload = JSON.stringify(value, null, 2);
  assert(!payload.includes(tag), `SQL delimiter occurs in seed ${key}`);
  return parts[0] + tag + payload + tag + parts[2];
}
const data = seedDocument('game_data');

async function publicText(url, maxBytes) {
  const response = await fetch(url, { signal: AbortSignal.timeout(45000) });
  assert(response.ok, `Public source returned HTTP ${response.status}`);
  const bytes = new Uint8Array(await response.arrayBuffer());
  assert(bytes.length <= maxBytes, 'Public source exceeds the expected size');
  return { url: response.url, text: new TextDecoder().decode(bytes), bytes };
}

function walk(node, visit) {
  const pending = [node];
  while (pending.length) {
    const next = pending.pop();
    visit(next);
    ts.forEachChild(next, (child) => { pending.push(child); });
  }
}

function parse(source, requireCatalog = true) {
  const tree = ts.createSourceFile('reference.js', source, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  assert.equal(tree.parseDiagnostics.length, 0, 'Public source must parse without errors');
  const functions = [];
  walk(tree, (node) => {
    if (ts.isFunctionExpression(node)) functions.push(node);
  });
  const find = (predicate, label) => {
    const matches = functions.filter((fn) => predicate(source.slice(fn.getStart(tree), Math.min(fn.end, fn.getStart(tree) + 1500))));
    assert.equal(matches.length, 1, `Expected one ${label} initializer`);
    return matches[0].getText(tree);
  };
  return {
    tree,
    catalog: requireCatalog ? find((head) => /^function\s*\(n\)\s*\{\s*["']use strict["'];\s*var h\s*=\s*["']so_kin["'];\s*n\.ITEMS\s*=/.test(head), 'item catalog') : null,
    extras: functions.filter((fn) => /n\.HuyetSac\s*=/.test(source.slice(fn.getStart(tree), Math.min(fn.end, fn.getStart(tree) + 1500)))),
    titles: functions.filter((fn) => /^function\s*\(\)\s*\{\s*["']use strict["'];\s*var n\s*=\s*__ns_\.DanhHieu\s*=/.test(source.slice(fn.getStart(tree), Math.min(fn.end, fn.getStart(tree) + 250)))),
  };
}

function evaluate(catalog, extras, titles) {
  const seed = { OPTIONS: data.OPTIONS, CONFIG: data.CONFIG };
  const program = `"use strict";
    const ns = ${JSON.stringify(seed)};
    const __ns_ = ns;
    (${titles})();
    (${catalog})(ns);
    ${extras.map((source) => `(${source})(ns);`).join('\n')}
    JSON.stringify({ items: ns.ITEMS, prices: Object.fromEntries(Object.keys(ns.ITEMS).map(id => [id, ns.Inventory.salePrice(id)])) });`;
  return JSON.parse(vm.runInNewContext(program, Object.create(null), {
    timeout: 3000, contextCodeGeneration: { strings: false, wasm: false },
  }));
}

const page = await publicText(entryUrl, 1024 * 1024);
const scripts = [...page.text.matchAll(/<script\b[^>]*\bsrc\s*=\s*["']([^"']+)["']/gi)]
  .map((match) => new URL(match[1], page.url))
  .filter((url) => /^\/src\/game\.[a-z\d]+\.js$/.test(url.pathname));
assert.equal(scripts.length, 1, 'Expected one public game bundle');
assert.equal(scripts[0].origin, new URL(page.url).origin, 'Game bundle must belong to the public site');
const source = await publicText(scripts[0], 20 * 1024 * 1024);
const remote = parse(source.text);
assert.equal(remote.extras.length, 1, 'Expected one final-item initializer');
assert.equal(remote.titles.length, 1, 'Expected one title-card initializer');
const reference = evaluate(remote.catalog, remote.extras.map((fn) => fn.getText(remote.tree)), remote.titles[0].getText(remote.tree));

const itemIds = Object.keys(data.ITEMS).sort();
assert.deepEqual(Object.keys(reference.items).sort(), itemIds, 'Reference catalog changed; review added/removed items before updating prices');
for (const id of itemIds) {
  const fields = (item) => [item.type, item.grade, item.slot || null];
  assert.deepEqual(fields(reference.items[id]), fields(data.ITEMS[id]), `Pricing attributes differ for ${id}; review catalog before updating prices`);
  assert(Number.isSafeInteger(reference.prices[id]) && reference.prices[id] >= 0, `Invalid reference price for ${id}`);
}

// Check the actual original frontend resolver against the public one for every
// final item, including the six items initialized later by HuyetSac.
const localSource = await readFile(path.join(root, 'frontend/src/engine/02_items_skills_and_quests.js'), 'utf8');
const local = parse(localSource);
const localFinal = parse(await readFile(path.join(root, 'frontend/src/engine/09_hud_and_modal_controllers.js'), 'utf8'), false);
const localCore = parse(await readFile(path.join(root, 'frontend/src/engine/01_core_config_and_realms.js'), 'utf8'), false);
assert.equal(localFinal.extras.length, 1, 'Expected one local final-item initializer');
assert.equal(localCore.titles.length, 1, 'Expected one local title-card initializer');
const localPrices = evaluate(local.catalog, localFinal.extras.map((fn) => fn.getText(localFinal.tree)), localCore.titles[0].getText(localCore.tree)).prices;
assert.deepEqual(localPrices, reference.prices, 'Frontend price rules differ from the public source');

const shopArrays = [];
const outfitArrays = [];
const literal = (node) => JSON.parse(vm.runInNewContext(`JSON.stringify(${node.getText(remote.tree)})`, Object.create(null), {
  timeout: 500, contextCodeGeneration: { strings: false, wasm: false },
}));
walk(remote.tree, (node) => {
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsToken
      && ts.isPropertyAccessExpression(node.left) && node.left.name.text === 'SHOP'
      && ts.isArrayLiteralExpression(node.right)) {
    shopArrays.push({ rows: literal(node.right), node });
  }
  if (ts.isPropertyAssignment(node) && node.name.getText(remote.tree) === 'OUTFITS'
      && ts.isArrayLiteralExpression(node.initializer)) outfitArrays.push(literal(node.initializer));
});
assert(outfitArrays.some((rows) => JSON.stringify(rows) === JSON.stringify(data.OPTIONS.OUTFITS)), 'Outfit sale exclusions changed');

const checkedShops = {};
for (const group of ['Talismans', 'Formations', 'Food', 'PhapBao']) {
  const expected = data[group].SHOP;
  const ids = (rows) => rows.map((row) => row.id).sort().join('|');
  const matches = shopArrays.filter(({ rows }) => ids(rows) === ids(expected));
  assert.equal(matches.length, 1, `Expected one ${group} shop price table`);
  assert.deepEqual(matches[0].rows, expected, `Reference ${group} shop prices changed; review before updating`);
  checkedShops[group] = expected.length;
  if (group === 'PhapBao') {
    let parent = matches[0].node.parent;
    while (parent && !ts.isFunctionExpression(parent)) parent = parent.parent;
    assert(parent, 'Missing PhapBao initializer');
    const flags = [];
    walk(parent.body, (node) => {
      if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsToken
          && ts.isPropertyAccessExpression(node.left) && node.left.name.text === 'DROP_ONLY') flags.push(literal(node.right));
    });
    assert.deepEqual(flags, [true], 'Public PhapBao must remain drop-only');
    assert.equal(data.PhapBao.DROP_ONLY, true, 'Local PhapBao must remain drop-only');
  }
}

const priceMap = Object.fromEntries(itemIds.map((id) => [id, reference.prices[id]]));
const positive = Object.values(priceMap).filter((price) => price > 0).length;
if (write) {
  for (const id of itemIds) data.ITEMS[id].sellPrice = priceMap[id];
  const provenance = {
    entryUrl, resolvedPageUrl: page.url, bundleUrl: source.url,
    checkedAt: new Date().toISOString(), bundleSha256: digest(source.bytes),
    priceMapSha256: digest(JSON.stringify(priceMap)),
    itemCount: itemIds.length, sellableItems: positive, notSellableItems: itemIds.length - positive,
    verifiedShopRows: checkedShops, phapBaoDropOnly: true,
    note: 'sellPrice is NPC resale in Linh Thach per unit. Zero means no NPC resale; it does not create an NPC purchase offer. All final item IDs, type/grade/slot, frontend resale outputs, outfit exclusions and these shop tables were verified against the public bundle.',
  };
  // Update both seed documents atomically in the sole SQL source. SQL startup
  // never replaces catalog rows already edited in a running PostgreSQL server.
  assert.equal(await readFile(dataPath, 'utf8'), initialSql, 'SQL bundle changed during verification; rerun after reviewing those edits');
  const suffix = `.pricing-${randomUUID()}.tmp`;
  const draft = dataPath + suffix;
  try {
    const updated = replaceSeedDocument(replaceSeedDocument(initialSql, 'game_data', data), 'item_pricing_source', provenance);
    await writeFile(draft, updated, { flag: 'wx' });
    assert.equal(await readFile(dataPath, 'utf8'), initialSql, 'SQL bundle changed before replacement; no data was replaced');
    await rename(draft, dataPath);
  } finally {
    await unlink(draft).catch((error) => { if (error.code !== 'ENOENT') throw error; });
  }
}
for (const id of itemIds) assert.equal(data.ITEMS[id].sellPrice, priceMap[id], `Stored sellPrice mismatch for ${id}; run with --write after reviewing the source`);
const provenance = seedDocument('item_pricing_source', await readFile(dataPath, 'utf8'));
assert.equal(provenance.priceMapSha256, digest(JSON.stringify(priceMap)), 'Price provenance is stale');
assert.equal(provenance.bundleSha256, digest(source.bytes), 'Public bundle changed; review and update provenance');
console.log(`PASS public parity: ${itemIds.length} items (${positive} sellable, ${itemIds.length - positive} not sellable), ${Object.values(checkedShops).reduce((a, b) => a + b, 0)} shop rows; DROP_ONLY preserved.`);
console.log(`Reference: ${source.url}\nSHA-256: ${provenance.bundleSha256}`);
