import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';
import { copyWebBundle } from './package-web.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, '..');
const webDir = path.join(rootDir, 'web');
const mobileDist = path.join(rootDir, 'dist/mobile');
const wwwDir = path.join(mobileDist, 'www');
const androidDir = path.join(mobileDist, 'android/app/src/main');

fs.mkdirSync(androidDir, { recursive: true });
copyWebBundle(wwwDir, webDir);

// Preserve native activity, theme, FileProvider and permission declarations.
fs.copyFileSync(path.join(rootDir, 'mobile/android/app/src/main/AndroidManifest.xml'), path.join(androidDir, 'AndroidManifest.xml'));
// Use the same server URL and WebView security settings as the native project.
const capacitorConfig = JSON.parse(fs.readFileSync(path.join(rootDir, 'mobile/capacitor.config.json'), 'utf8'));
capacitorConfig.webDir = 'www';
fs.writeFileSync(path.join(mobileDist, 'capacitor.config.json'), `${JSON.stringify(capacitorConfig, null, 2)}\n`);
fs.rmSync(path.join(mobileDist, 'capacitor.config.ts'), { force: true });

console.log('[Build Mobile] Staged web/config/manifest at:', mobileDist, '(native builds use mobile/)');
