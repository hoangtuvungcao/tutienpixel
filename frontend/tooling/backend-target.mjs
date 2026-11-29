export const DEFAULT_BACKEND = 'http://127.0.0.1:3001';
const LOCAL_BACKENDS = [DEFAULT_BACKEND, 'http://127.0.0.1:3101'];

export async function isPixelBackend(target, timeoutMs = 500) {
  try {
    const response = await fetch(`${target}/health`, { signal: AbortSignal.timeout(timeoutMs) });
    if (!response.ok) return false;
    const health = await response.json();
    return health?.ok === true && health.service === 'tutienpixel-rust-server';
  } catch {
    return false;
  }
}

export async function resolveBackendTarget({ configuredBackend, discover = true } = {}) {
  if (configuredBackend) return configuredBackend;
  // Build output keeps its same-origin runtime configuration. Only Vite's
  // development/preview proxy discovers a local running game server.
  if (discover) {
    for (const target of LOCAL_BACKENDS) {
      if (await isPixelBackend(target)) return target;
    }
  }
  // Preserve the normal local port when the backend starts after Vite.
  return DEFAULT_BACKEND;
}
