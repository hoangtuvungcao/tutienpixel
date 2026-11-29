import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import path from 'path';
import fs from 'node:fs';
import { validateWebBundle } from '../scripts/package-web.mjs';
import { resolveBackendTarget } from './tooling/backend-target.mjs';
import { frontendReleasePlugin } from '../scripts/frontend-release.mjs';

export default defineConfig(async ({ command }) => {
  const backend = await resolveBackendTarget({
    configuredBackend: process.env.TUTIEN_BACKEND,
    discover: command === 'serve'
  });
  // Gateway's same-origin connection and the Rust upgrade route both use /.
  // Keep ordinary page requests and Vite's own HMR socket on the frontend.
  const gameSocketProxy = {
    target: backend.replace(/^http/, 'ws'),
    ws: true,
    bypass(request: { headers: Record<string, string | string[] | undefined>; url?: string }) {
      const isGameSocket = request.headers.upgrade?.toString().toLowerCase() === 'websocket'
        && request.headers['sec-websocket-protocol'] !== 'vite-hmr';
      return isGameSocket ? undefined : request.url || '/';
    }
  };
  return {
  plugins: [react(), frontendReleasePlugin({ extraPaths: ['styles', 'manifest.webmanifest'] }), {
    name: 'serve-local-game-styles',
    configureServer(server) {
      const styleRoot = path.resolve(__dirname, '../web/styles');
      // CSS is edited in web/; do not ask an older backend build for it.
      server.middlewares.use((request, response, next) => {
        if (!request.url?.startsWith('/styles/')) return next();
        let relative;
        try { relative = decodeURIComponent(request.url.split('?')[0].slice('/styles/'.length)); }
        catch { response.statusCode = 400; response.end(); return; }
        const file = path.resolve(styleRoot, relative);
        if (!file.startsWith(styleRoot + path.sep) || path.extname(file) !== '.css') {
          response.statusCode = 403; response.end(); return;
        }
        fs.readFile(file, (error, data) => {
          if (error) { response.statusCode = 404; response.end(); return; }
          response.setHeader('Content-Type', 'text/css; charset=utf-8');
          response.setHeader('Cache-Control', 'no-cache');
          response.end(data);
        });
      });
    }
  }, {
    name: 'validate-runtime-web-resources',
    apply: 'build',
    // CSS and art remain server-owned files in web/. Check them after Vite
    // writes its chunks so missing runtime files still make the build fail.
    closeBundle() { validateWebBundle(path.resolve(__dirname, '../web'), { requireReleaseManifest: true }); }
  }],
  publicDir: false,
  worker: {
    format: 'es',
    rollupOptions: { output: { hashCharacters: 'hex', entryFileNames: 'js/workers/[name]-[hash].js', chunkFileNames: 'js/workers/[name]-[hash].js' } }
  },
  build: {
    outDir: path.resolve(__dirname, '../web'),
    emptyOutDir: false,
    // Production output should not ship the readable development bundle.
    // Keep public entrypoints stable; internal hashed URLs pin the build's bytes.
    minify: true,
    sourcemap: false,
    chunkSizeWarningLimit: 20000,
    rollupOptions: {
      input: {
        game: path.resolve(__dirname, 'index.html'),
        admin: path.resolve(__dirname, 'admin.html'),
      },
      output: {
        hashCharacters: 'hex',
        entryFileNames: (chunk) => chunk.name === 'game' ? 'js/app.js' : 'js/[name].js',
        chunkFileNames: 'js/[name]-[hash].js',
        assetFileNames: 'assets/[name]-[hash][extname]',
        manualChunks(id) {
          if (id.includes('node_modules')) {
            return 'react-vendor';
          }
          if (
            id.includes('01_core_config_and_realms') ||
            id.includes('02_items_skills_and_quests') ||
            id.includes('03_cultivation_and_game_systems')
          ) {
            return 'engine-core-data';
          }
          if (
            id.includes('04_character_and_weapon_sprites') ||
            id.includes('05_world_maps_and_environment_art')
          ) {
            return 'engine-sprites-maps';
          }
          if (
            id.includes('06_tilemap_audio_and_combat_vfx') ||
            id.includes('07_cutscenes_and_dao_animations')
          ) {
            return 'engine-vfx-cutscenes';
          }
          if (
            id.includes('08_entities_network_and_gateway') ||
            id.includes('09_hud_and_modal_controllers') ||
            id.includes('10_scenes_and_game_bootstrap')
          ) {
            return 'engine-network-ui';
          }
        }
      }
    }
  },
  server: {
    host: '0.0.0.0',
    port: 5173,
    proxy: {
      '/api': backend,
      '/auth': backend,
      '/rest': backend,
      '/ws': { target: backend.replace(/^http/, 'ws'), ws: true },
      '^/(?:\\?.*)?$': gameSocketProxy,
      '/assets': backend,
      '/landing-assets': backend,
      '/manifest.webmanifest': backend
    }
  },
  preview: {
    // Built files are local; only live game traffic belongs to the backend.
    proxy: {
      '/api': backend,
      '/auth': backend,
      '/rest': backend,
      '/ws': { target: backend.replace(/^http/, 'ws'), ws: true },
      '^/(?:\\?.*)?$': gameSocketProxy
    }
  }
  };
});
