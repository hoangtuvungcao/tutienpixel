import { readFile } from 'node:fs/promises';

export const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

const RESERVED_GAME_PORTS = new Set(['3001', '3100', '3101', '5173', '5174']);

export function validateLabUrl(input, acknowledgement, labPort = process.env.PIXEL_LAB_PORT ?? '3181') {
  const url = new URL(input);
  if (acknowledgement !== 'disposable') throw new Error('Pass --lab-ack disposable only for a disposable lab with its own database.');
  if (!/^\d{1,5}$/.test(String(labPort)) || Number(labPort) < 1024 || Number(labPort) > 65535 || RESERVED_GAME_PORTS.has(String(Number(labPort)))) {
    throw new Error('PIXEL_LAB_PORT must be an unreserved dedicated lab port between 1024 and 65535.');
  }
  if (url.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(url.hostname) || !url.port || url.username || url.password || url.pathname !== '/' || url.search || url.hash) {
    throw new Error('Lab URL must be an explicit loopback HTTP origin with a port, e.g. http://127.0.0.1:3181.');
  }
  if (RESERVED_GAME_PORTS.has(url.port)) throw new Error('Refusing known game/development ports; use a separate disposable lab port.');
  if (url.port !== String(Number(labPort))) throw new Error(`Lab URL must use the dedicated lab port ${Number(labPort)} (set PIXEL_LAB_PORT for a custom lab port).`);
  return url.origin;
}

export async function fetchLabRequest(origin, pathname, init = {}) {
  const base = new URL(origin);
  const target = new URL(pathname, base);
  if (target.origin !== base.origin) throw new Error('Lab request path must stay on the validated lab origin.');
  const response = await fetch(target, { ...init, redirect: 'error' });
  if (response.url && new URL(response.url).origin !== base.origin) {
    throw new Error('Lab request escaped its validated origin.');
  }
  return response;
}

export function parseOptions(argv) {
  const values = {};
  for (let i = 0; i < argv.length; i++) {
    if (!/^--[a-z-]+$/.test(argv[i])) throw new Error(`Unexpected argument: ${argv[i]}`);
    const key = argv[i].slice(2);
    if (key === 'help') { values.help = true; continue; }
    if (i + 1 >= argv.length || argv[i + 1].startsWith('--')) throw new Error(`Missing value for --${key}`);
    values[key] = argv[++i];
  }
  const known = ['help', 'url', 'lab-ack', 'scenario', 'rooms', 'stages', 'duration', 'warmup', 'connect-rate', 'signup-rate', 'timeout', 'move-hz', 'ping-hz', 'attack-hz', 'combat', 'enemy-types', 'accounts', 'out', 'cgroup', 'cgroup-path', 'max-rtt', 'max-gap', 'min-snapshot-hz', 'stop-on-fail'];
  for (const key of Object.keys(values)) if (!known.includes(key)) throw new Error(`Unknown option --${key}`);
  if (values.help) return { help: true };
  const number = (key, fallback, min, max) => {
    const n = Number(values[key] ?? fallback);
    if (!Number.isFinite(n) || n < min || n > max) throw new Error(`--${key} must be between ${min} and ${max}`);
    return n;
  };
  const stages = (values.stages ?? '50,100,200,400').split(',').map(Number);
  if (!stages.length || stages.some((n, i) => !Number.isInteger(n) || n < 1 || n > 3000 || (i && n <= stages[i - 1]))) throw new Error('--stages must be strictly increasing integers between 1 and 3000');
  const scenario = values.scenario ?? 'hotspot';
  if (!['hotspot', 'distributed'].includes(scenario)) throw new Error('--scenario must be hotspot or distributed');
  const boolean = (key, fallback) => {
    const v = values[key] ?? fallback;
    if (!['true', 'false'].includes(v)) throw new Error(`--${key} must be true or false`);
    return v === 'true';
  };
  const rooms = number('rooms', 5, 1, 10);
  if (!Number.isInteger(rooms)) throw new Error('--rooms must be an integer');
  const enemyTypes = values['enemy-types']?.split(',');
  if (enemyTypes && (enemyTypes.length > 100 || enemyTypes.some(type => !/^[a-z0-9_]{1,64}$/.test(type)))) throw new Error('--enemy-types must be comma-separated native enemy type IDs');
  return {
    origin: validateLabUrl(values.url ?? '', values['lab-ack']), scenario, rooms, stages,
    duration: number('duration', 90, 2, 1800), warmup: number('warmup', 5, 0, 120),
    connectRate: number('connect-rate', 10, 0.2, 100), signupRate: number('signup-rate', 4, 0.1, 20),
    timeout: number('timeout', 30, 1, 120), moveHz: number('move-hz', 10, 0.2, 20),
    pingHz: number('ping-hz', 1, 0.1, 5), attackHz: number('attack-hz', 1, 0.1, 4),
    maxRtt: number('max-rtt', 200, 1, 60000), maxGap: number('max-gap', 150, 100, 60000), minSnapshotHz: number('min-snapshot-hz', 9, 0.1, 10),
    combat: boolean('combat', 'true'), stopOnFail: boolean('stop-on-fail', 'true'),
    enemyTypes,
    accountsPath: values.accounts, out: values.out, cgroup: values['cgroup-path'] ?? values.cgroup,
  };
}

export function eligibleEnemy(enemy, allowedTypes) {
  return !!enemy && !enemy.d && !(enemy.hp <= 0) && Number.isFinite(enemy.x) && Number.isFinite(enemy.y)
    && (!allowedTypes?.length || allowedTypes.includes(enemy.t));
}

// Forest story guards are real enemies but inappropriate for an ordinary-PvE
// workload. Stay outside their actual 140px aggro range with a movement margin.
export function choosePveIntent(enemies, x, y, allowedTypes) {
  const hazards = allowedTypes?.length ? enemies.filter(e => eligibleEnemy(e) && !allowedTypes.includes(e.t)
    && (['tieu_su', 'kiep_tac'].includes(e.t) || (e.hm ?? e.hp) >= 1000)) : [];
  let danger, dangerDistance = Infinity;
  for (const hazard of hazards) {
    const distance = Math.hypot(hazard.x - x, hazard.y - y);
    if (distance < 200 && distance < dangerDistance) { danger = hazard; dangerDistance = distance; }
  }
  if (danger) {
    const dx = x - danger.x, dy = y - danger.y, norm = Math.hypot(dx, dy) || 1;
    return { escape: { x: x + (dx || (!dy ? 1 : 0)) / norm * 220, y: y + dy / norm * 220 }, avoidingHazard: true };
  }
  let enemy, best = Infinity;
  for (const candidate of enemies) {
    if (!eligibleEnemy(candidate, allowedTypes)) continue;
    const vx = candidate.x - x, vy = candidate.y - y, d2 = vx * vx + vy * vy;
    if (d2 >= best) continue;
    const blocked = hazards.some(hazard => {
      const projection = d2 ? Math.max(0, Math.min(1, ((hazard.x - x) * vx + (hazard.y - y) * vy) / d2)) : 0;
      return Math.hypot(hazard.x - (x + vx * projection), hazard.y - (y + vy * projection)) < 180;
    });
    if (!blocked) { best = d2; enemy = candidate; }
  }
  return { enemy, avoidingHazard: false };
}

// Fixed-width histogram keeps memory bounded independently of players/duration.
export class Histogram {
  constructor(max = 60000) { this.bins = new Uint32Array(max + 1); this.count = 0; this.sum = 0; this.max = 0; }
  add(value) {
    if (!Number.isFinite(value) || value < 0) return;
    this.bins[Math.min(this.bins.length - 1, Math.round(value))]++;
    this.count++; this.sum += value; this.max = Math.max(this.max, value);
  }
  percentile(p) {
    if (!this.count) return null;
    const target = Math.max(1, Math.ceil(this.count * p)); let count = 0;
    for (let i = 0; i < this.bins.length; i++) { count += this.bins[i]; if (count >= target) return i; }
    return this.max;
  }
  summary() { return { count: this.count, mean: this.count ? +(this.sum / this.count).toFixed(2) : null, p50: this.percentile(.5), p95: this.percentile(.95), p99: this.percentile(.99), max: +this.max.toFixed(2), unit: 'ms', percentileResolutionMs: 1 }; }
}

export function stageVerdict(metrics, thresholds) {
  const reasons = [];
  if (metrics.ready !== metrics.target) reasons.push('target_not_reached');
  if (metrics.dropped > 0) reasons.push('clients_disconnected');
  if (metrics.serverErrors > 0 || metrics.parseErrors > 0) reasons.push('protocol_or_server_errors');
  if (metrics.snapshotApplyErrors > 0 || metrics.snapshotWaitingForResync > 0) reasons.push('snapshot_delta_errors');
  if (metrics.stalledClients > 0) reasons.push('snapshot_stalls');
  if (!metrics.pingRtt.count || metrics.pingRtt.p95 > thresholds.maxRtt) reasons.push('ping_p95');
  // A healthy majority must not hide a blocked client's command stream. Credit
  // at most one real in-flight request, separately for every measured client.
  const clientPings = metrics.clientPings;
  if (!Array.isArray(clientPings) || clientPings.length !== metrics.target || clientPings.some(p =>
    !Number.isFinite(p.sent) || p.sent <= 0 || !Number.isFinite(p.pongs) || p.pongs < 0
    || !Number.isFinite(p.pending) || p.pending < 0 || !Number.isFinite(p.oldestPendingMs) || !Number.isFinite(p.maxPendingAgeMs)
    || (p.pongs + Math.min(1, p.pending)) / p.sent < .95)) reasons.push('ping_replies_missing');
  if (Array.isArray(clientPings) && clientPings.some(p => p.oldestPendingMs > 2000 || p.maxPendingAgeMs > 2000)) reasons.push('ping_pending_over_2s');
  if (!metrics.snapshotGap.count || metrics.snapshotGap.p95 > thresholds.maxGap) reasons.push('snapshot_gap_p95');
  if (metrics.minClientSnapshotHz < (thresholds.minSnapshotHz ?? 9)) reasons.push('snapshot_rate_below_threshold');
  if (thresholds.combat) {
    if (!metrics.ownEnemyHits) reasons.push('combat_not_verified');
    const residence = metrics.workload?.initialMapResidenceFraction, downed = metrics.workload?.downedClientFraction;
    if (!Number.isFinite(residence) || residence < .95 || residence > 1) reasons.push('combat_map_residence_below_threshold');
    if (!Number.isFinite(downed) || downed < 0 || downed > .10) reasons.push('combat_downed_fraction_above_threshold');
  }
  if (thresholds.cgroup || metrics.resourceMonitoringRequested) {
    const resources = metrics.resources;
    if (metrics.resourceErrors > 0 || metrics.resourceError || !resources || !Number.isFinite(resources.samples) || !Number.isFinite(resources.sampledSeconds) || !Number.isFinite(resources.maxSampleGapMs)
      || resources.samples < Math.max(2, Math.floor(metrics.durationSeconds ?? 0) + 1)
      || resources.sampledSeconds < (metrics.durationSeconds ?? 0) - .05 || resources.maxSampleGapMs > 2000) reasons.push('resource_sampling_failed');
  }
  if ([metrics.resources?.memoryEventsDelta, metrics.resources?.memoryEventsLifetime, metrics.cgroupLifetimeMemoryEvents].some(events =>
    Object.entries(events ?? {}).some(([key, value]) => ['oom', 'oom_kill', 'oom_group_kill'].includes(key) && value > 0))) reasons.push('server_memory_exhausted');
  // A saturated driver cannot establish the server's capacity limit.
  const generatorLimited = metrics.eventLoopLag.p95 > 50 || metrics.driverCpuCores > .9;
  return { pass: !reasons.length && !generatorLimited, reasons, generatorLimited };
}

export async function sampleCgroup(path) {
  if (!path) return null;
  const read = name => readFile(`${path}/${name}`, 'utf8').then(s => s.trim());
  const [memory, maximum, cpu, events, quota, peak] = await Promise.all([...['memory.current', 'memory.max', 'cpu.stat', 'memory.events', 'cpu.max'].map(read), read('memory.peak').catch(() => null)]);
  const fields = s => Object.fromEntries(s.split('\n').map(line => { const [key, value] = line.split(/\s+/); return [key, Number(value)]; }));
  const sample = { at: Date.now(), memoryBytes: Number(memory), memoryPeakBytes: peak === null ? null : Number(peak), memoryLimitBytes: maximum === 'max' ? null : Number(maximum), cpu: fields(cpu), memoryEvents: fields(events), cpuMax: quota };
  const [cpuQuota, cpuPeriod, ...extra] = quota.split(/\s+/);
  if (!memory || !Number.isFinite(sample.memoryBytes) || sample.memoryBytes < 0
    || (maximum !== 'max' && (!maximum || !Number.isFinite(sample.memoryLimitBytes) || sample.memoryLimitBytes <= 0))
    || (peak !== null && (!peak || !Number.isFinite(sample.memoryPeakBytes) || sample.memoryPeakBytes < 0))
    || !Number.isFinite(sample.cpu.usage_usec) || sample.cpu.usage_usec < 0
    || ['oom', 'oom_kill'].some(key => !Number.isFinite(sample.memoryEvents[key]) || sample.memoryEvents[key] < 0)
    || extra.length || !Number.isFinite(Number(cpuPeriod)) || Number(cpuPeriod) <= 0
    || (cpuQuota !== 'max' && (!Number.isFinite(Number(cpuQuota)) || Number(cpuQuota) <= 0))) throw new Error('Invalid or incomplete cgroup-v2 resource sample');
  return sample;
}

export function summarizeResources(samples) {
  if (!samples.length) return null;
  const first = samples[0], last = samples.at(-1), seconds = (last.at - first.at) / 1000;
  const delta = key => (last.cpu[key] ?? 0) - (first.cpu[key] ?? 0);
  const [quota, period] = last.cpuMax.split(/\s+/).map(Number);
  const cpuLimit = Number.isFinite(quota) ? quota / period : null;
  return { samples: samples.length, sampledSeconds: seconds, maxSampleGapMs: Math.max(0, ...samples.slice(1).map((sample, i) => sample.at - samples[i].at)), cpuLimitCores: cpuLimit,
    meanCpuCores: seconds ? +(delta('usage_usec') / 1e6 / seconds).toFixed(3) : null,
    cpuPercentOfQuota: seconds && cpuLimit ? +(delta('usage_usec') / 1e6 / seconds / cpuLimit * 100).toFixed(2) : null,
    throttledPeriods: delta('nr_throttled'), totalPeriods: delta('nr_periods'),
    percentPeriodsThrottled: delta('nr_periods') ? +(delta('nr_throttled') / delta('nr_periods') * 100).toFixed(2) : null,
    throttledSeconds: delta('throttled_usec') / 1e6,
    minMemoryMiB: +(Math.min(...samples.map(s => s.memoryBytes)) / 1048576).toFixed(2),
    peakSampledMemoryMiB: +(Math.max(...samples.map(s => s.memoryBytes)) / 1048576).toFixed(2),
    cgroupLifetimePeakMemoryMiB: last.memoryPeakBytes ? +(last.memoryPeakBytes / 1048576).toFixed(2) : null,
    memoryLimitMiB: last.memoryLimitBytes ? +(last.memoryLimitBytes / 1048576).toFixed(2) : null,
    memoryEventsDelta: Object.fromEntries(Object.keys(last.memoryEvents).map(key => [key, last.memoryEvents[key] - (first.memoryEvents[key] ?? 0)])),
    memoryEventsLifetime: Object.fromEntries([...new Set(samples.flatMap(sample => Object.keys(sample.memoryEvents)))].map(key => [key, Math.max(...samples.map(sample => sample.memoryEvents[key] ?? 0))])) };
}

export function validateAccountCache(cache, origin) {
  if (cache?.version !== 1 || cache.labOrigin !== origin || !Array.isArray(cache.accounts)) throw new Error('Account cache must be version 1 and belong to this exact lab origin.');
  for (const account of cache.accounts) if (typeof account.token !== 'string' || !account.token.startsWith('tok_') || !/^lab[a-z0-9_]{3,60}$/.test(account.username) || !/^Lab[a-zA-Z0-9]{1,9}$/.test(account.name)) throw new Error('Cache contains an invalid/non-lab account.');
  return cache.accounts;
}
