import { RuntimeConfig } from '../types/gameTypes';

export function initializeRuntimeConfig(): RuntimeConfig {
  // Ensure URL query contains ?choi so direct root visits enter the game immediately
  try {
    if (typeof window !== 'undefined' && window.location && window.history?.replaceState) {
      const search = window.location.search || '';
      if (!/(?:^|[?&])choi(?:[=&]|$)/.test(search)) {
        const nextQuery = search ? `${search}&choi` : '?choi';
        window.history.replaceState(
          null,
          '',
          `${window.location.pathname}${nextQuery}${window.location.hash || ''}`
        );
      }
    }
  } catch (err) {
    console.warn('[RuntimeConfig] Could not normalize query string:', err);
  }

  const config: RuntimeConfig = {
    supabaseUrl: window.location.origin,
    supabaseAnonKey: 'tutienpixel-rust-standalone-key',
    serverUrl: 'auto',
    serverUrlTrongNuoc: '',
    saveIntervalSec: 20,
    netTickHz: 10,
    eventBudgetHz: 30,
    turnstileSiteKey: '',
    environment: 'production'
  };

  window.PNTT_RUNTIME_CONFIG = config;
  return config;
}
