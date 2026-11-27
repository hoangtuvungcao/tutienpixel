// Keep the local Capacitor fallback complete, including icons and game art.
import { fileURLToPath } from 'node:url';
import { copyWebBundle } from '../scripts/package-web.mjs';
copyWebBundle(fileURLToPath(new URL('./www/', import.meta.url)));
console.log("[mobile] www/ ready");
