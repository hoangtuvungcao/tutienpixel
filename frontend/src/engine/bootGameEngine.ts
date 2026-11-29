import { initializeRuntimeConfig } from '../config/runtimeConfig';
import { initializeSupabaseAuthClient } from '../services/supabaseAuthClient';
import { startupDiagnostics } from './startupDiagnostics.js';

let hasBooted = false;
let bootPromise: Promise<void> | null = null;

export function initializeTuTienGameEngine(): Promise<void> {
  if (hasBooted) return Promise.resolve();
  if (bootPromise) return bootPromise;
  bootPromise = (async () => {
    // Legacy modules capture Net.url/anonKey during module evaluation. Keep
    // their entire import graph behind configuration and auth initialization.
    initializeRuntimeConfig();
    initializeSupabaseAuthClient();
    window.__ns_ = window.__ns_ || {};
    window.__ns_.StartupPerformance = startupDiagnostics;
    startupDiagnostics.mark('engine-import-start');
    await import('./engineModules');
    startupDiagnostics.mark('engine-imported');
    if (typeof window.__ns_?.bootEngine !== 'function') {
      throw new Error('Không tìm thấy bộ khởi động trò chơi. Hãy tải lại trang.');
    }
    await window.__ns_.bootEngine();
    startupDiagnostics.mark('boot-ready');
    hasBooted = true;
  })().catch((error) => {
    bootPromise = null;
    hasBooted = false;
    throw error;
  });
  return bootPromise;
}
