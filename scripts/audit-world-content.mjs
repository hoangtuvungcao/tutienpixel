#!/usr/bin/env node
// Read-only content audit. Reads the actual SQL and Rust expansion declarations;
// does not add a second spawn list or touch a running game's database.
// Run: node scripts/audit-world-content.mjs [--json] [--runtime-tests]
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = new URL('../', import.meta.url);
const sql = readFileSync(new URL('database.sql', root), 'utf8');
const parts = sql.split('$pixel_seed_world_data$');
assert.equal(parts.length, 3, 'Expected one authoritative SQL world fixture');
const world = JSON.parse(parts[1]);
const source = readFileSync(new URL('src/state_world_population.rs', root), 'utf8');
const rules = readFileSync(new URL('src/state_map_rules.rs', root), 'utf8');
const state = readFileSync(new URL('src/state.rs', root), 'utf8');
assert.match(rules, /population::enrich\(&mut map\)/, 'The actual map loader must apply the population expansion');
assert.match(state, /map_rules::daily_map\(map\.clone\(\), Self::now_ms\(\)\)/, 'Room/client map definitions must use materialized maps');
const prefix = source.match(/const PREFIX: &str = "([^"]+)";/)?.[1];
assert.ok(prefix, 'Expansion prefix missing');
const expansions = [...source.matchAll(/Expansion \{\s*map: "([^"]+)",\s*stock_signature: (0x[0-9a-f]+),\s*spawns: &\[([\s\S]*?)\],\s*\}/g)].map(match => ({
  map: match[1],
  signature: BigInt(match[2]),
  spawns: [...match[3].matchAll(/\("([^"]+)", (\d+), (\d+)\)/g)].map(spawn => ({ type: spawn[1], tx: Number(spawn[2]), ty: Number(spawn[3]) })),
}));
assert.ok(expansions.length > 0, 'No recognized expansion declarations; update this audit if the Rust declaration format changes');
const declarations = source.split('const EXPANSIONS: &[Expansion] = &[')[1]?.split('\n];')[0];
assert.ok(declarations, 'The stock expansion declaration block is missing');
assert.equal(expansions.length, [...declarations.matchAll(/Expansion\s*\{/g)].length, 'Some Rust expansion declarations were not parsed; update the audit parser');
assert.equal(expansions.length, new Set(expansions.map(expansion => expansion.map)).size, 'Duplicate expansion map');

const maps = new Map();
for (const map of Object.values(world.MapData)) if (typeof map?.id === 'string') {
  if (maps.has(map.id)) assert.deepEqual(maps.get(map.id), map, `${map.id}: catalog aliases disagree`);
  else maps.set(map.id, map);
}
function canonical(value) {
  if (Array.isArray(value)) return value.map(canonical);
  return value && typeof value === 'object'
    ? Object.fromEntries(Object.keys(value).sort().map(key => [key, canonical(value[key])]))
    : value;
}
function signature(spawns) {
  let hash = 14695981039346656037n;
  for (const spawn of spawns) for (const byte of Buffer.from(`${JSON.stringify(canonical(spawn))}\n`)) {
    hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 1099511628211n);
  }
  return hash;
}
function tileWalkable(map, x, y) {
  return x >= 0 && y >= 0 && x < map.width && y < map.height
    && map.legend[Array.from(map.ground[y] ?? '')[x]]?.block === false
    && !['props', 'decorations'].some(field => (map[field] ?? []).some(prop => prop.block === true && prop.tx === x && prop.ty === y));
}
function reachableTiles(map) {
  const key = (x, y) => `${x},${y}`;
  const queue = [[map.spawn.tx, map.spawn.ty]];
  const seen = new Set([key(...queue[0])]);
  for (let index = 0; index < queue.length; index++) {
    const [x, y] = queue[index];
    for (const point of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) {
      if (tileWalkable(map, ...point) && !seen.has(key(...point))) {
        seen.add(key(...point));
        queue.push(point);
      }
    }
  }
  return seen;
}
function count(collection) {
  const spawns = [...collection].flatMap(map => map.enemies ?? []);
  return { spawns: spawns.length, bosses: spawns.filter(spawn => world.ENEMY_DEFS[spawn.type]?.isBoss === true).length };
}
const before = count(maps.values());
for (const map of maps.values()) {
  assert.ok(Number.isInteger(map.width) && map.width > 0 && Number.isInteger(map.height) && map.height > 0, `${map.id}: invalid dimensions`);
  for (const spawn of map.enemies ?? []) assert.ok(world.ENEMY_DEFS[spawn.type], `${map.id}: unknown enemy ${spawn.type}`);
  for (const portal of map.portals ?? []) assert.ok(maps.has(portal.toMap), `${map.id}: unknown portal destination ${portal.toMap}`);
}

const additions = [];
for (const expansion of expansions) {
  const map = maps.get(expansion.map);
  assert.ok(map, `Expansion uses unknown map ${expansion.map}`);
  assert.equal(map.scope, 'shared', `${map.id}: expansion must remain on a shared adventure map`);
  assert.notEqual(map.populationExpansion, false, `${map.id}: stock SQL fixture unexpectedly opts out`);
  assert.equal(signature(map.enemies ?? []), expansion.signature, `${map.id}: SQL spawn signature no longer matches Rust guard; expansion would not apply`);
  const reachable = reachableTiles(map);
  const occupied = new Set((map.enemies ?? []).map(spawn => `${spawn.tx},${spawn.ty}`));
  const ids = new Set((map.enemies ?? []).map(spawn => spawn.id));
  let bosses = 0;
  for (const [index, spawn] of expansion.spawns.entries()) {
    const id = `${prefix}${map.id}_${index + 1}`;
    const point = `${spawn.tx},${spawn.ty}`;
    const def = world.ENEMY_DEFS[spawn.type];
    assert.ok(def, `${map.id}: unknown added enemy ${spawn.type}`);
    assert.ok(!ids.has(id) && !occupied.has(point), `${map.id}: duplicate expansion spawn ${id}/${point}`);
    ids.add(id);
    occupied.add(point);
    assert.ok(tileWalkable(map, spawn.tx, spawn.ty), `${map.id}: blocked added spawn ${point}`);
    assert.ok(reachable.has(point), `${map.id}: added spawn ${point} unreachable from player entry`);
    for (const field of ['props', 'decorations', 'interactables', 'bossBoards']) {
      assert.ok(!(map[field] ?? []).some(prop => prop.tx === spawn.tx && prop.ty === spawn.ty), `${map.id}: ${point} overlaps ${field}`);
    }
    const distance = def.isBoss ? 8 : 4;
    for (const entry of [map.spawn, ...(map.portals ?? [])]) {
      assert.ok((spawn.tx - entry.tx) ** 2 + (spawn.ty - entry.ty) ** 2 >= distance ** 2, `${map.id}: ${id} too near player entry/portal`);
    }
    if (def.isBoss) {
      bosses++;
      assert.equal(def.respawnSec, 3600, `${id}: existing boss respawn balance changed`);
      for (const objective of (map.props ?? []).filter(prop => prop.type === 'npc' || prop.type === 'cave_chest' || typeof prop.chopTask === 'string')) {
        assert.ok((spawn.tx - objective.tx) ** 2 + (spawn.ty - objective.ty) ** 2 >= 81, `${map.id}: added boss threatens story/profession objective ${objective.id}`);
      }
    }
  }
  additions.push({ map: map.id, name: map.name, before: map.enemies.length, after: map.enemies.length + expansion.spawns.length, addedBosses: bosses });
}
const addedSpawns = expansions.reduce((sum, expansion) => sum + expansion.spawns.length, 0);
const addedBosses = additions.reduce((sum, expansion) => sum + expansion.addedBosses, 0);
// Historical first-wave checkpoint, not another gameplay spawn list. Keep the
// new work distinguishable from the already shipped forty-mob/three-boss wave.
const previousExpansion = { spawns: 232, bosses: 11 };
const secondWave = {
  regularSpawns: before.spawns + addedSpawns - previousExpansion.spawns - (before.bosses + addedBosses - previousExpansion.bosses),
  bossSpawns: before.bosses + addedBosses - previousExpansion.bosses,
  maps: Object.entries({ mo_linh_thach: 14, thach_phong_thung_lung: 8, hac_phong_linh: 15, van_can: 21 }).map(([id, previous]) => ({
    map: id, before: previous, after: additions.find(entry => entry.map === id)?.after,
  })),
};
const report = {
  game: 'Tu Tiên Pixel',
  scope: 'Repository SQL defaults and the actual Rust expansion declarations; no database accessed or changed',
  maps: maps.size,
  catalogEntriesIncludingAliases: Object.keys(world.MapData).length,
  enemyDefinitions: Object.keys(world.ENEMY_DEFS).length,
  before,
  after: { spawns: before.spawns + addedSpawns, bosses: before.bosses + addedBosses },
  previousExpansion,
  secondWave,
  addedRegularSpawns: addedSpawns - addedBosses,
  addedBossSpawns: addedBosses,
  expandedMaps: additions,
  allAddedPositionsWalkableAndReachable: true,
  limitations: [
    'Static spawn counts exclude event-created enemies and do not represent simultaneously active rooms.',
    'Progression gates remain authoritative; tile reachability does not bypass quest or realm requirements.',
    'This audit validates declared stock expansion data. Use --runtime-tests to also run real Rust loader/room/idempotency/customization tests.',
  ],
};
if (process.argv.includes('--runtime-tests')) {
  // Test support is isolated in memory; strip deployment DB settings to ensure
  // the explicit runtime verification never uses a live PostgreSQL database.
  const env = { ...process.env };
  for (const key of ['DATABASE_URL', 'THIENDAOH5_TEST_DATABASE_URL', 'GAME2_TEST_DATABASE_URL', 'PIXEL_TEST_DATABASE_URL']) delete env[key];
  const result = spawnSync('cargo', ['test', '--bin', 'tutienpixel-server', 'map_rules::population::tests::', '--', '--test-threads=1'], { cwd: fileURLToPath(root), env, stdio: 'inherit' });
  assert.equal(result.error, undefined, result.error?.message);
  assert.equal(result.status, 0, 'Rust population/room runtime verification failed');
  report.runtimePopulationTests = 'passed';
}
if (process.argv.includes('--json')) console.log(JSON.stringify(report, null, 2));
else {
  console.log(`PASS ${report.game}: ${maps.size} distinct maps (${report.catalogEntriesIncludingAliases} entries with aliases); ${report.enemyDefinitions} enemy definitions.`);
  console.log(`PASS guarded stock expansion: ${before.spawns} -> ${report.after.spawns} spawns; ${before.bosses} -> ${report.after.bosses} boss spawns; ${addedSpawns - addedBosses} added regular enemies + ${addedBosses} bosses on ${expansions.length} maps.`);
  console.log(`PASS second wave beyond the previous ${previousExpansion.spawns}/${previousExpansion.bosses} checkpoint: +${secondWave.regularSpawns} regular enemies +${secondWave.bossSpawns} bosses; benchmark forest remains at ${additions.find(entry => entry.map === 'thanh_truc_lam').after} spawns.`);
  console.log('PASS all added positions reference existing enemies, match the actual Rust stock signatures, are walkable/reachable, and avoid portals and story/profession objectives.');
  for (const entry of additions) console.log(`  ${entry.name} (${entry.map}): ${entry.before} -> ${entry.after}${entry.addedBosses ? `; +${entry.addedBosses} boss` : ''}`);
}
