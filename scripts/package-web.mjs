import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const webEntries = ['index.html', 'admin.html', 'manifest.webmanifest', 'js', 'styles', 'assets', 'landing-assets'];

export function validateWebBundle(sourceDir = path.join(rootDir, 'web')) {
  for (const entry of webEntries) {
    if (!fs.existsSync(path.join(sourceDir, entry))) throw new Error(`Missing web bundle entry: ${entry}. Run npm run build in frontend first.`);
  }
  for (const page of ['index.html', 'admin.html']) {
    const html = fs.readFileSync(path.join(sourceDir, page), 'utf8');
    for (const [, value] of html.matchAll(/(?:src|href)=["']([^"']+)["']/g)) {
      if (/^(?:[a-z]+:|\/\/|#)/i.test(value)) continue;
      const relative = decodeURIComponent(value.split(/[?#]/)[0]).replace(/^\/+/, '');
      if (!relative) continue;
      const target = path.resolve(sourceDir, relative);
      if (!target.startsWith(`${path.resolve(sourceDir)}${path.sep}`) || !fs.statSync(target, { throwIfNoEntry: false })?.isFile()) {
        throw new Error(`Missing web resource referenced by ${page}: ${value}`);
      }
    }
  }
  return webEntries;
}

// Include every runtime asset, not only JavaScript and CSS. The same staging
// operation is shared by the web archive and both Capacitor entry points.
export function copyWebBundle(destination, sourceDir = path.join(rootDir, 'web')) {
  validateWebBundle(sourceDir);
  const source = path.resolve(sourceDir);
  const target = path.resolve(destination);
  const sourceToTarget = path.relative(source, target);
  const targetToSource = path.relative(target, source);
  const isWithin = (relative) => relative === '' || (!path.isAbsolute(relative) && relative !== '..' && !relative.startsWith(`..${path.sep}`));
  if (isWithin(sourceToTarget) || isWithin(targetToSource)) {
    throw new Error('Web staging destination must be separate from the source directory.');
  }
  fs.mkdirSync(target, { recursive: true });
  for (const entry of webEntries) {
    const output = path.join(target, entry);
    fs.rmSync(output, { recursive: true, force: true });
    fs.cpSync(path.join(source, entry), output, { recursive: true });
  }
  return target;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const destination = process.argv[2] || path.join(rootDir, 'dist/web');
  console.log('[Build Web] Complete bundle staged at:', copyWebBundle(destination));
}
