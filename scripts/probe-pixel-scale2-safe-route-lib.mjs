// Distinct preventive route variant. The original scale2 probe remains immutable.
// Pixel move is coordinate/bounds/speed-credit based: it has no terrain or player
// separation collision and no automatic portals. enter is explicit (128px).
export * from './probe-pixel-scale2-lib.mjs';
import { eligibleEnemy } from './probe-pixel-scale2-lib.mjs';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const TILE = 32, CLEARANCE = 32;
const point = p => ({ x: p.tx * TILE + 16, y: p.ty * TILE + 16 });
const dist = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);
const strong = (type, def) => ['tieu_su', 'kiep_tac'].includes(type) || def?.hp >= 1000;

export function segmentClear(a, b, circles, allowEscape = false) {
  if (![a.x, a.y, b.x, b.y].every(Number.isFinite)) return false;
  const dx = b.x - a.x, dy = b.y - a.y, length2 = dx * dx + dy * dy;
  return circles.every(c => {
    const before = dist(a, c), after = dist(b, c);
    const t = length2 ? Math.max(0, Math.min(1, ((c.x - a.x) * dx + (c.y - a.y) * dy) / length2)) : 0;
    const closest = Math.hypot(a.x + dx * t - c.x, a.y + dy * t - c.y);
    return closest >= c.r - .001 || allowEscape && before < c.r && after > before && closest >= before - .001;
  });
}

export function buildRouteGeometry(world, expectedMap = 'thanh_truc_lam') {
  const maps = Object.values(world?.MapData ?? {});
  const map = maps.find(m => m?.id === expectedMap), village = maps.find(m => m?.id === 'tan_vien');
  if (!map || !village || !Number.isInteger(map.width) || !Number.isInteger(map.height)
    || map.width < 2 || map.width > 200 || map.height < 2 || map.height > 200
    || !Array.isArray(map.portals) || !Array.isArray(map.enemies) || !world?.ENEMY_DEFS) throw new Error('Invalid authoritative native route catalog');
  const validPortal = p => Number.isFinite(p.tx) && Number.isFinite(p.ty) && typeof p.toMap === 'string';
  if (map.portals.some(p => !validPortal(p)) || !village.portals?.some(p => validPortal(p) && p.toMap === expectedMap)) throw new Error('Missing/invalid native portal catalog');
  const width = map.width * TILE, height = map.height * TILE;
  const circles = map.portals.map(p => ({ ...point(p), r: 128 + CLEARANCE, kind: 'portal', toMap: p.toMap }));
  for (const spawn of map.enemies) {
    const def = world.ENEMY_DEFS[spawn.type];
    if (!strong(spawn.type, def)) continue;
    if (![spawn.tx, spawn.ty, def?.aggro, def?.wanderRadius, def?.speed].every(Number.isFinite)) throw new Error('Incomplete native guard geometry');
    // Every unaggroed guard remains inside its actual circular wander radius.
    // A 350ms speed margin also covers a delayed snapshot/command boundary.
    circles.push({ ...point(spawn), r: Math.max(0, def.aggro) + Math.max(0, def.wanderRadius) + CLEARANCE + Math.max(0, def.speed) * .35,
      kind: 'guard', type: spawn.type });
  }
  const inside = p => p.x >= 16 && p.y >= 16 && p.x <= width - 16 && p.y <= height - 16;
  const safe = p => inside(p) && circles.every(c => dist(p, c) >= c.r);
  const nodes = [], ids = new Map();
  for (let ty = 0; ty < map.height; ty++) for (let tx = 0; tx < map.width; tx++) {
    const p = point({ tx, ty });
    if (safe(p)) { ids.set(`${tx}:${ty}`, nodes.length); nodes.push({ ...p, tx, ty, neighbors: [] }); }
  }
  for (const p of nodes) for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
    if (!dx && !dy) continue;
    const id = ids.get(`${p.tx + dx}:${p.ty + dy}`);
    if (id !== undefined && segmentClear(p, nodes[id], circles)) p.neighbors.push(id);
  }
  if (!nodes.length) throw new Error('Native map has no safe navigation nodes');
  const sourceHash = createHash('sha256').update(JSON.stringify({ map, village, enemyDefs: world.ENEMY_DEFS })).digest('hex');
  return { mapId: expectedMap, map, village, enemyDefs: world.ENEMY_DEFS, width, height, circles, nodes, sourceHash };
}

export function readRouteCatalog(lab, expectedMap) {
  if (!/^[a-f0-9]{64}$/.test(lab?.id ?? '')) throw new Error('Route catalog requires the verified lab container');
  // Read-only SQL, after the immutable lab and exact account population checks.
  const sql = "SELECT json_build_object('MapData',(SELECT jsonb_object_agg(key,value) FROM jsonb_each(document_value->'MapData') WHERE value->>'id' IN ('thanh_truc_lam','tan_vien')),'ENEMY_DEFS',document_value->'ENEMY_DEFS') FROM pixel.runtime_documents WHERE document_key='world_data';";
  const raw = execFileSync('docker', ['exec', '--user', 'postgres', lab.id, 'psql', '--no-psqlrc', '-U', 'pixel_lab', '-d', 'pixel_lab', '--tuples-only', '--no-align', '--set', 'ON_ERROR_STOP=1', '--command', sql], { encoding: 'utf8', timeout: 30000 }).trim();
  return buildRouteGeometry(JSON.parse(raw), expectedMap);
}

export function routeCircles(geometry, enemies = [], allowedTypes) {
  const circles = [...geometry.circles];
  for (const enemy of enemies) {
    if (!eligibleEnemy(enemy) || allowedTypes?.includes(enemy.t) || !strong(enemy.t, { hp: enemy.hm ?? enemy.hp })) continue;
    const def = geometry.enemyDefs[enemy.t];
    if (!def) throw new Error(`Unknown native hazard type ${enemy.t}`);
    circles.push({ x: enemy.x, y: enemy.y, r: Math.max(0, def.aggro ?? 0) + CLEARANCE + Math.max(0, def.speed ?? 0) * .35, kind: 'liveGuard' });
  }
  return circles;
}

export function findSafeWaypoint(current, target, geometry, circles = geometry.circles) {
  if (segmentClear(current, target, circles, true)) return target;
  // Static graph nodes/edges were already checked once when SQL was read.
  const dynamic = circles.slice(geometry.circles.length);
  const nodes = geometry.nodes, safe = p => dynamic.every(c => dist(p, c) >= c.r - .001);
  let start = -1, goal = -1, startDistance = Infinity, goalDistance = Infinity;
  for (let i = 0; i < nodes.length; i++) {
    const p = nodes[i];
    if (!safe(p)) continue;
    const from = dist(current, p), to = dist(target, p);
    if (from < startDistance && segmentClear(current, p, circles, true)) { start = i; startDistance = from; }
    if (to < goalDistance && segmentClear(p, target, circles)) { goal = i; goalDistance = to; }
  }
  if (start < 0 || goal < 0) return null;
  const queue = [start], previous = new Int32Array(nodes.length).fill(-1); previous[start] = start;
  for (let cursor = 0; cursor < queue.length && previous[goal] < 0; cursor++) {
    const id = queue[cursor];
    for (const next of nodes[id].neighbors) if (previous[next] < 0 && safe(nodes[next]) && segmentClear(nodes[id], nodes[next], dynamic)) {
      previous[next] = id; queue.push(next);
    }
  }
  if (previous[goal] < 0) return null;
  let next = goal;
  while (previous[next] !== start && next !== start) next = previous[next];
  const waypoint = next === start ? target : nodes[next];
  return segmentClear(current, waypoint, circles, true) ? waypoint : nodes[start];
}

export function chooseSafePveIntent(enemies, x, y, allowedTypes, geometry, index = 0, now = 0) {
  if (!geometry) throw new Error('Safe-route gameplay requires the SQL-verified native catalog');
  const current = { x, y }, circles = routeCircles(geometry, enemies, allowedTypes);
  const safe = p => p.x >= 16 && p.y >= 16 && p.x <= geometry.width - 16 && p.y <= geometry.height - 16 && circles.every(c => dist(p, c) >= c.r);
  const candidates = enemies.filter(e => eligibleEnemy(e, allowedTypes) && safe(e)).sort((a, b) => dist(current, a) - dist(current, b) || String(a.id).localeCompare(String(b.id)));
  for (const enemy of candidates) {
    const waypoint = findSafeWaypoint(current, enemy, geometry, circles);
    if (waypoint) return { enemy, waypoint, approachingEnemy: waypoint === enemy, avoidingHazard: !segmentClear(current, enemy, circles) };
  }
  // No weakened quota/clock: when ordinary enemies are dead or unsafe, patrol
  // deterministic safe positions and continue the same 10Hz move schedule.
  const offset = (index * 17 + Math.floor(now / 4000) * 29) % geometry.nodes.length;
  for (let n = 0; n < geometry.nodes.length; n++) {
    const patrol = geometry.nodes[(offset + n) % geometry.nodes.length];
    if (!safe(patrol)) continue;
    const waypoint = findSafeWaypoint(current, patrol, geometry, circles);
    if (waypoint) return { waypoint, approachingEnemy: false, avoidingHazard: true };
  }
  return { waypoint: current, approachingEnemy: false, avoidingHazard: true };
}

export function advanceSafeMove(current, target, maximumStep, stopDistance, geometry, enemies, allowedTypes) {
  const dx = target.x - current.x, dy = target.y - current.y, length = Math.hypot(dx, dy);
  const step = Math.min(maximumStep, Math.max(0, length - stopDistance));
  const next = length ? { x: current.x + dx / length * step, y: current.y + dy / length * step } : { ...current };
  const inBounds = next.x >= 16 && next.y >= 16 && next.x <= geometry.width - 16 && next.y <= geometry.height - 16;
  if (!inBounds || step > 0 && !segmentClear(current, next, routeCircles(geometry, enemies, allowedTypes), true)) return { ...current, step: 0, blocked: true };
  return { ...next, step, blocked: false };
}

export function nativeStagePrecondition(players, options) {
  return players.map(p => ({ client: p.index, ready: p.ready, map: p.mapId, channel: p.khu, downed: p.downed, snapshotSq: p.snapshotSq,
    expectedChannel: options.scenario === 'distributed' ? p.index % options.rooms + 1 : 1 }))
    .filter(p => !p.ready || p.map !== options.expectedMap || p.channel !== p.expectedChannel || p.downed || !Number.isSafeInteger(p.snapshotSq) || p.snapshotSq < 0);
}
