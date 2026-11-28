import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { copyWebBundle, validateWebBundle } from '../../scripts/package-web.mjs';

function bundleFixture(t) {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'pixel-package-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const source = path.join(base, 'web');
  for (const entry of ['js/app.js', 'styles/main.css', 'assets/website/logo.png', 'landing-assets/icon.webp', 'manifest.webmanifest']) {
    fs.mkdirSync(path.dirname(path.join(source, entry)), { recursive: true });
    fs.writeFileSync(path.join(source, entry), entry);
  }
  fs.writeFileSync(path.join(source, 'index.html'), '<link href="styles/main.css"><link href="assets/website/logo.png"><link href="landing-assets/icon.webp"><script src="/js/app.js"></script>');
  fs.writeFileSync(path.join(source, 'admin.html'), '<link href="styles/main.css"><script src="/js/app.js"></script>');
  return { source, destination: path.join(base, 'staged') };
}

test('web staging preserves icons, art, CSS, manifest and JS and removes stale files', (t) => {
  const { source, destination } = bundleFixture(t);
  copyWebBundle(destination, source);
  for (const entry of ['index.html', 'admin.html', 'manifest.webmanifest', 'styles/main.css', 'js/app.js', 'assets/website/logo.png', 'landing-assets/icon.webp']) {
    assert.equal(fs.readFileSync(path.join(destination, entry), 'utf8'), fs.readFileSync(path.join(source, entry), 'utf8'));
  }
  fs.writeFileSync(path.join(destination, 'js/stale.js'), 'old chunk');
  copyWebBundle(destination, source);
  assert.equal(fs.existsSync(path.join(destination, 'js/stale.js')), false);
});

test('staging rejects an incomplete build before modifying an existing destination', (t) => {
  const { source, destination } = bundleFixture(t);
  copyWebBundle(destination, source);
  fs.rmSync(path.join(source, 'assets/website/logo.png'));
  assert.throws(() => copyWebBundle(destination, source), /Missing web resource/);
  assert.equal(fs.existsSync(path.join(destination, 'assets/website/logo.png')), true);
});

test('staging refuses source overlap and resource traversal', (t) => {
  const { source } = bundleFixture(t);
  assert.throws(() => copyWebBundle(source, source), /separate/);
  assert.throws(() => copyWebBundle(path.join(source, 'output'), source), /separate/);
  assert.throws(() => copyWebBundle(path.dirname(source), source), /separate/);
  assert.throws(() => copyWebBundle(path.parse(source).root, source), /separate/);
  fs.appendFileSync(path.join(source, 'index.html'), '<link href="../outside.css">');
  assert.throws(() => validateWebBundle(source), /Missing web resource/);
});

test('every frontend release script includes the TypeScript build gate', () => {
  const pkg = JSON.parse(fs.readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
  assert.match(pkg.scripts.build, /npm run typecheck && vite build/);
  for (const target of ['build:web', 'build:pc', 'build:mobile']) assert.match(pkg.scripts[target], /^npm run build(?:\s|$)/, target);
});

test('admin page and its own resources must be present before packaging', (t) => {
  const { source, destination } = bundleFixture(t);
  fs.writeFileSync(path.join(source, 'admin.html'), '<script src="/js/missing-admin.js"></script>');
  assert.throws(() => copyWebBundle(destination, source), /Missing web resource referenced by admin.html/);
  assert.equal(fs.existsSync(destination), false);
  fs.rmSync(path.join(source, 'admin.html'));
  assert.throws(() => validateWebBundle(source), /Missing web bundle entry: admin.html/);
});

test('mobile packaging uses the native config and desktop includes its runtime icon', () => {
  const mobile = fs.readFileSync(new URL('../../scripts/package-mobile.mjs', import.meta.url), 'utf8');
  assert.match(mobile, /mobile\/capacitor\.config\.json/);
  assert.match(mobile, /copyWebBundle\(wwwDir/);
  const prepare = fs.readFileSync(new URL('../../mobile/prepare-www.mjs', import.meta.url), 'utf8');
  assert.match(prepare, /copyWebBundle\(/);
  const pc = fs.readFileSync(new URL('../../scripts/package-pc.mjs', import.meta.url), 'utf8');
  assert.match(pc, /desktop\/icon\.png/);
  assert.match(pc, /GAME_BASE_DIR=/);
  assert.match(pc, /\/health/);
});

test('server deployment stages every SQLx migration without bundling mutable player data', () => {
  const migrations = fs.readdirSync(new URL('../../migrations/', import.meta.url))
    .filter((name) => name.endsWith('.sql'))
    .sort();
  assert.ok(migrations.includes('0002_runtime_storage.sql'));

  const buildAll = fs.readFileSync(new URL('../../scripts/build-all.sh', import.meta.url), 'utf8');
  assert.match(buildAll, /migrations\/\*\.sql.*dist\/migrations/);

  const dockerfile = fs.readFileSync(new URL('../../Dockerfile', import.meta.url), 'utf8');
  assert.match(dockerfile, /COPY --from=builder --chown=10001:10001 \/src\/migrations\/ \/app\/migrations\//);
  assert.match(dockerfile, /HEALTHCHECK[^\n]*\\\n\s+CMD curl[^\n]*\/ready/);
  assert.match(dockerfile, /USER 10001:10001/);
  assert.doesNotMatch(dockerfile, /COPY\s+(?:--[^\n]+\s+)?data\/(?:accounts|sects|market|chien_bang|phong_dia|tournaments)\.json/);

  const ignore = fs.readFileSync(new URL('../../.dockerignore', import.meta.url), 'utf8');
  assert.match(ignore, /data\/\*/);
  assert.match(ignore, /!data\/game_data\.json/);
  assert.match(ignore, /!data\/world_data\.json/);

  const compose = fs.readFileSync(new URL('../../compose.yaml', import.meta.url), 'utf8');
  assert.match(compose, /condition: service_healthy/);
  assert.match(compose, /pixel-runtime-data:\/app\/data/);
  assert.match(compose, /postgres-data:\/var\/lib\/postgresql\/data/);
});
