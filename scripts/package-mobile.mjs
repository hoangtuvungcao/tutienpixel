import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';
import { copyWebBundle } from './package-web.mjs';
import mobileServerConfig from '../mobile/mobile-server-config.cjs';

const { createCapacitorConfig } = mobileServerConfig;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, '..');
const webDir = path.join(rootDir, 'web');
const mobileDist = path.join(rootDir, 'dist/mobile');
const wwwDir = path.join(mobileDist, 'www');
const androidDir = path.join(mobileDist, 'android/app/src/main');

// Validate environment overrides before changing an existing staged bundle.
const baseConfig = JSON.parse(fs.readFileSync(path.join(rootDir, 'mobile/capacitor.config.json'), 'utf8'));
const capacitorConfig = { ...createCapacitorConfig(baseConfig), webDir: 'www' };

fs.mkdirSync(androidDir, { recursive: true });
copyWebBundle(wwwDir, webDir);

// Preserve native activity, theme, FileProvider and permission declarations.
fs.copyFileSync(path.join(rootDir, 'mobile/android/app/src/main/AndroidManifest.xml'), path.join(androidDir, 'AndroidManifest.xml'));
// Use the same server URL and WebView security settings as the native project.
fs.writeFileSync(path.join(mobileDist, 'capacitor.config.json'), `${JSON.stringify(capacitorConfig, null, 2)}\n`);
fs.rmSync(path.join(mobileDist, 'capacitor.config.ts'), { force: true });

console.log('[Build Mobile] Staged web/config/manifest at:', mobileDist, '(native builds use mobile/)');
