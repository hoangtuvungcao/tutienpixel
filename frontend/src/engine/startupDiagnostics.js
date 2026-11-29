// Small, bounded startup diagnostics; no URLs, tokens or character data are retained.
const stages = new Set([
  "boot-start", "engine-import-start", "engine-imported", "init-start", "init-ready",
  "core-assets-start", "core-assets-ready", "world-requested", "world-assets-ready",
  "first-playable", "boot-ready",
]);

export function createStartupDiagnostics(prefix, runtime = globalThis, options = {}) {
  const clock = runtime.performance;
  const now = () => typeof clock?.now === "function" ? clock.now() : 0;
  const times = Object.create(null);
  const longTasks = { enabled: false, count: 0, totalMs: 0, maxMs: 0 };
  let observer, completed = false, resources;
  const consume = (entries) => {
    for (const entry of entries) {
      const duration = Number.isFinite(entry.duration) ? Math.max(0, entry.duration) : 0;
      longTasks.count++, longTasks.totalMs += duration;
      longTasks.maxMs = Math.max(longTasks.maxMs, duration);
    }
  };
  const summarizeResources = (until) => {
    const totals = { reportedEntries: 0, transferBytes: 0, encodedBodyBytes: 0, decodedBodyBytes: 0, unreportedTransferEntries: 0 };
    try {
      for (const entry of clock?.getEntriesByType?.("resource") || []) {
        if (entry.responseEnd > until || entry.startTime > until) continue;
        totals.reportedEntries++;
        for (const [source, target] of [["transferSize", "transferBytes"], ["encodedBodySize", "encodedBodyBytes"], ["decodedBodySize", "decodedBodyBytes"]]) {
          if (Number.isFinite(entry[source]) && entry[source] > 0) totals[target] += entry[source];
        }
        // Zero may mean a cache hit or unavailable cross-origin timing. It is
        // deliberately not reported as a measured cache-hit ratio.
        if (!(entry.transferSize > 0)) totals.unreportedTransferEntries++;
      }
    } catch {}
    return totals;
  };
  const mark = (stage) => {
    if (!stages.has(stage) || Object.hasOwn(times, stage)) return false;
    times[stage] = now();
    try { clock?.mark?.(`${prefix}:${stage}`); } catch {}
    if (stage === "first-playable") {
      try { consume(observer?.takeRecords?.() || []); observer?.disconnect(); } catch {}
      completed = true;
      resources = summarizeResources(times[stage]);
    }
    return true;
  };
  const elapsed = (from, to) => Object.hasOwn(times, from) && Object.hasOwn(times, to) ? Math.max(0, times[to] - times[from]) : null;
  const snapshot = () => ({
    version: 1, completed, stagesMs: { ...times },
    engineImportMs: elapsed("engine-import-start", "engine-imported"),
    worldRequestToFrameMs: elapsed("world-requested", "first-playable"),
    // This includes login/character creation and must not be labelled a pure
    // download or engine-load duration.
    navigationToFirstWorldMs: times["first-playable"] ?? null,
    longTasks: { ...longTasks }, resourceTiming: { ...(resources || summarizeResources(now())) },
  });
  const Observer = runtime.PerformanceObserver;
  if (options.observeLongTasks && Observer && (!Observer.supportedEntryTypes || Observer.supportedEntryTypes.includes("longtask"))) {
    try {
      observer = new Observer((list) => { if (!completed) consume(list.getEntries()); });
      observer.observe({ type: "longtask" });
      longTasks.enabled = true;
    } catch {}
  }
  mark("boot-start");
  return Object.freeze({ mark, snapshot });
}

export const startupDiagnostics = createStartupDiagnostics("pntt", globalThis, {
  observeLongTasks: /(?:^|[?&])perf(?:[=&]|$)/.test(globalThis.location?.search || ""),
});
