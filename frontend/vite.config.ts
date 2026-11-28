import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import path from 'path';
import { validateWebBundle } from '../scripts/package-web.mjs';

const backend = process.env.TUTIEN_BACKEND || 'http://127.0.0.1:3001';

export default defineConfig({
  plugins: [react(), {
    name: 'validate-runtime-web-resources',
    apply: 'build',
    // CSS and art remain server-owned files in web/. Check them after Vite
    // writes its chunks so missing runtime files still make the build fail.
    closeBundle() { validateWebBundle(path.resolve(__dirname, '../web')); }
  }],
  publicDir: false,
  build: {
    outDir: path.resolve(__dirname, '../web'),
    emptyOutDir: false,
    // Production output should not ship the readable development bundle.
    // Keep filenames and asset layout stable so server/mobile packaging stays unchanged.
    minify: true,
    sourcemap: false,
    chunkSizeWarningLimit: 20000,
    rollupOptions: {
      input: {
        game: path.resolve(__dirname, 'index.html'),
        admin: path.resolve(__dirname, 'admin.html'),
      },
      output: {
        entryFileNames: (chunk) => chunk.name === 'game' ? 'js/app.js' : 'js/[name].js',
        chunkFileNames: 'js/[name].js',
        assetFileNames: 'assets/[name].[ext]',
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
      '/styles': backend,
      '/assets': backend,
      '/landing-assets': backend,
      '/manifest.webmanifest': backend
    }
  }
});
