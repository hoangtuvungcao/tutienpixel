import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { capturedPngCrcRepairs, validatePngCrc } from './repair-captured-png-crc.mjs';
import { releaseManifestName, verifyReleaseManifest } from './frontend-release.mjs';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const webEntries = ['index.html', 'admin.html', 'manifest.webmanifest', 'js', 'styles', 'assets', 'landing-assets'];

function references(text, extension) {
  const found = [];
  const collect = (pattern, group = 1, fromRoot = false) => {
    for (const match of text.matchAll(pattern)) found.push({ value: match[group], fromRoot });
  };
  if (extension === '.html') {
    collect(/(?:src|href)=["']([^"']+)["']/g);
  } else if (extension === '.css') {
    text = text.replace(/\/\*[\s\S]*?\*\//g, '');
    collect(/url\(\s*["']?([^"')]+?)["']?\s*\)/g);
    collect(/@import\s+["']([^"']+)["']/g);
  } else if (extension === '.js' || extension === '.mjs') {
    // Vite emits relative module specifiers, including lazy chunks. Keep this
    // check independent of frontend node_modules so native staging can run
    // against an already built web directory.
    // Already-built native bundles may keep several declarations on one line,
    // and minifiers omit spaces around import/export braces.
    collect(/(?:^|[;\n}])\s*import\s*["']([^"']+)["']/g);
    collect(/(?:^|[;\n}])\s*(?:import|export)\s*[^;]*?\bfrom\s*["']([^"']+)["']/g);
    collect(/\bimport\s*\(\s*["']([^"']+)["']\s*(?:,|\))/g);
    collect(/\bnew\s+URL\(\s*["']([^"']+)["']\s*,\s*import\.meta\.url\s*\)/g);
    // CSS associated with a lazy module is fetched by the preload helper,
    // rather than by an import statement in that module.
    for (const [, deps] of text.matchAll(/\bm\.f\s*=\s*(\[[^\]]*\])/g)) {
      for (const value of JSON.parse(deps)) found.push({ value, fromRoot: true });
    }
  } else if (extension === '.webmanifest') {
    const manifest = JSON.parse(text);
    for (const icon of manifest.icons || []) if (icon.src) found.push({ value: icon.src });
    for (const screenshot of manifest.screenshots || []) if (screenshot.src) found.push({ value: screenshot.src });
    for (const shortcut of manifest.shortcuts || []) {
      for (const icon of shortcut.icons || []) if (icon.src) found.push({ value: icon.src });
    }
  }
  return found;
}

function validateGameAssets(source, scripts) {
  const catalogs = {};
  // The two embedded public metadata maps are JSON objects of path -> scalar.
  // Inspect their data without evaluating any game code during packaging.
  const executable = scripts.join('\n').replace(/\b(ASSET_MANIFEST|ASSET_VERSIONS)\s*=\s*(\{[^}]*\})/g, (_match, name, data) => {
    catalogs[name] = { ...catalogs[name], ...JSON.parse(data) };
    return '';
  });
  for (const [asset, bytes] of Object.entries(catalogs.ASSET_MANIFEST || {})) {
    const file = path.resolve(source, asset);
    if (!asset.startsWith('assets/') || !file.startsWith(`${source}${path.sep}`)) throw new Error(`Invalid runtime game asset: ${asset}`);
    if (!fs.statSync(file, { throwIfNoEntry: false })?.isFile()) {
      // The captured client retained 561 retired novice-sheet entries. Its
      // renderer uses costumes/ and procedural layers instead. Preserve the
      // source metadata, but only allow this absent family while no reachable
      // executable module references it (even by a partial path).
      if (asset.startsWith('assets/sprites/novice/') && !executable.includes('novice')) continue;
      throw new Error(`Missing runtime game asset: ${asset}`);
    }
    const content = fs.readFileSync(file);
    const version = catalogs.ASSET_VERSIONS?.[asset];
    const digest = createHash('sha256').update(content).digest('hex');
    const repair = capturedPngCrcRepairs[asset];
    if (repair && digest === repair.capturedSha256) {
      throw new Error(`Captured runtime PNG has invalid chunk checksums: ${asset}. Run node scripts/repair-captured-png-crc.mjs --repair before packaging.`);
    }
    // Five captured PNGs have invalid chunk checksums. Their local repair only
    // changes CRC fields; require the reviewed repaired hash for these paths
    // with either the captured or repaired version in embedded metadata.
    const matchesVersion = repair
      ? version && (repair.capturedSha256.startsWith(version) || repair.repairedSha256.startsWith(version))
        && digest === repair.repairedSha256 && validatePngCrc(content)
      : !version || digest.startsWith(version);
    if (content.length !== bytes || !matchesVersion) {
      throw new Error(`Runtime game asset differs from its original size/hash: ${asset}`);
    }
  }
}

export function validateWebBundle(sourceDir = path.join(rootDir, 'web'), { requireReleaseManifest = false } = {}) {
  for (const entry of webEntries) {
    if (!fs.existsSync(path.join(sourceDir, entry))) throw new Error(`Missing web bundle entry: ${entry}. Run npm run build in frontend first.`);
  }
  const source = path.resolve(sourceDir);
  const pending = ['index.html', 'admin.html', 'manifest.webmanifest'];
  const visited = new Set();
  const scripts = [];
  for (let index = 0; index < pending.length; index++) {
    const page = pending[index];
    if (visited.has(page)) continue;
    visited.add(page);
    const extension = path.extname(page).toLowerCase();
    if (!['.html', '.css', '.js', '.mjs', '.webmanifest'].includes(extension)) continue;
    const text = fs.readFileSync(path.join(source, page), 'utf8');
    if (extension === '.js' || extension === '.mjs') scripts.push(text);
    for (const { value, fromRoot } of references(text, extension)) {
      if (/^(?:[a-z]+:|\/\/|#)/i.test(value)) continue;
      const relative = decodeURIComponent(value.split(/[?#]/)[0]);
      if (!relative) continue;
      const base = relative.startsWith('/') || fromRoot ? source : path.dirname(path.join(source, page));
      const target = path.resolve(base, relative.replace(/^\/+/, ''));
      const packagedPath = path.relative(source, target).split(path.sep).join('/');
      if (!target.startsWith(`${source}${path.sep}`)
        || !webEntries.some((entry) => packagedPath === entry || packagedPath.startsWith(`${entry}/`))
        || !fs.statSync(target, { throwIfNoEntry: false })?.isFile()) {
        throw new Error(`Missing web resource referenced by ${page}: ${value}`);
      }
      pending.push(packagedPath);
    }
  }
  validateGameAssets(source, scripts);
  const release = verifyReleaseManifest(source, { required: requireReleaseManifest });
  return release ? [...webEntries, releaseManifestName] : webEntries;
}

// Include every runtime asset, not only JavaScript and CSS. The same staging
// operation is shared by the web archive and both Capacitor entry points.
export function copyWebBundle(destination, sourceDir = path.join(rootDir, 'web')) {
  const entries = validateWebBundle(sourceDir);
  const source = path.resolve(sourceDir);
  const target = path.resolve(destination);
  const sourceToTarget = path.relative(source, target);
  const targetToSource = path.relative(target, source);
  const isWithin = (relative) => relative === '' || (!path.isAbsolute(relative) && relative !== '..' && !relative.startsWith(`..${path.sep}`));
  if (isWithin(sourceToTarget) || isWithin(targetToSource)) {
    throw new Error('Web staging destination must be separate from the source directory.');
  }
  fs.mkdirSync(target, { recursive: true });
  // A deliberate rollback to an older unmarked bundle must not keep the newer
  // release's inventory in the staging directory.
  if (!entries.includes(releaseManifestName)) fs.rmSync(path.join(target, releaseManifestName), { force: true });
  for (const entry of entries) {
    const output = path.join(target, entry);
    fs.rmSync(output, { recursive: true, force: true });
    fs.cpSync(path.join(source, entry), output, { recursive: true });
  }
  verifyReleaseManifest(target, { required: entries.includes(releaseManifestName) });
  return target;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const destination = process.argv[2] || path.join(rootDir, 'dist/web');
  console.log('[Build Web] Complete bundle staged at:', copyWebBundle(destination));
}
