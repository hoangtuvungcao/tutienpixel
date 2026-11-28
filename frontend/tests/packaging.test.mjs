import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createHash } from 'node:crypto';
import test from 'node:test';
import { copyWebBundle, validateWebBundle } from '../../scripts/package-web.mjs';
import { capturedPngCrcRepairs, repairPngCrc } from '../../scripts/repair-captured-png-crc.mjs';

function bundleFixture(t) {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'pixel-package-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const source = path.join(base, 'web');
  for (const entry of ['js/app.js', 'styles/main.css', 'assets/website/logo.png', 'landing-assets/icon.webp', 'manifest.webmanifest']) {
    fs.mkdirSync(path.dirname(path.join(source, entry)), { recursive: true });
    fs.writeFileSync(path.join(source, entry), entry);
  }
  fs.writeFileSync(path.join(source, 'manifest.webmanifest'), JSON.stringify({ icons: [{ src: 'assets/website/logo.png' }] }));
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

test('staging follows lazy chunks and their CSS and font dependencies before copying', (t) => {
  const { source, destination } = bundleFixture(t);
  fs.writeFileSync(path.join(source, 'js/app.js'), 'import "./shared.js";\nexport { value } from "./reexport.js";\nconst load = () => import("./lazy.js");');
  fs.writeFileSync(path.join(source, 'js/shared.js'), 'export const shared = 1;');
  fs.writeFileSync(path.join(source, 'js/reexport.js'), 'export const value = 1;');
  fs.writeFileSync(path.join(source, 'js/lazy.js'), 'const __vite__mapDeps=(i,m=__vite__mapDeps,d=(m.f||(m.f=["styles/lazy.css"])))=>i.map(i=>d[i]);');
  fs.writeFileSync(path.join(source, 'styles/lazy.css'), '@import "./font.css"; .portrait { background: url("../assets/website/logo.png?v=original"); }');
  fs.writeFileSync(path.join(source, 'styles/font.css'), '@font-face { src: url("../assets/test.woff2"); }');
  fs.writeFileSync(path.join(source, 'assets/test.woff2'), 'font');
  assert.doesNotThrow(() => validateWebBundle(source));
  fs.rmSync(path.join(source, 'js/lazy.js'));
  assert.throws(() => copyWebBundle(destination, source), /Missing web resource referenced by js\/app.js: .\/lazy.js/);
  assert.equal(fs.existsSync(destination), false);
  fs.writeFileSync(path.join(source, 'js/lazy.js'), 'const __vite__mapDeps=(i,m=__vite__mapDeps,d=(m.f||(m.f=["styles/lazy.css"])))=>i.map(i=>d[i]);');
  fs.rmSync(path.join(source, 'assets/test.woff2'));
  assert.throws(() => copyWebBundle(destination, source), /Missing web resource referenced by styles\/font.css: ..\/assets\/test.woff2/);
  assert.equal(fs.existsSync(destination), false);
});

test('staging follows compact same-line imports and reexports into runtime asset metadata', (t) => {
  const { source, destination } = bundleFixture(t);
  fs.writeFileSync(path.join(source, 'js/app.js'), 'import "./shared.js";import "./compact.js";');
  fs.writeFileSync(path.join(source, 'js/shared.js'), 'export const shared = 1;');
  assert.throws(() => copyWebBundle(destination, source), /Missing web resource referenced by js\/app.js: .\/compact.js/);
  assert.equal(fs.existsSync(destination), false);
  fs.writeFileSync(path.join(source, 'js/compact.js'), 'import{value}from"./values.js";export{value}from"./catalog.js";');
  assert.throws(() => copyWebBundle(destination, source), /Missing web resource referenced by js\/compact.js: .\/values.js/);
  fs.writeFileSync(path.join(source, 'js/values.js'), 'export const value = 1;');
  assert.throws(() => copyWebBundle(destination, source), /Missing web resource referenced by js\/compact.js: .\/catalog.js/);
  assert.equal(fs.existsSync(destination), false);

  const asset = 'assets/compact-chunk.png';
  const content = Buffer.from('original compact chunk asset');
  const manifest = { [asset]: content.length };
  const versions = { [asset]: createHash('sha256').update(content).digest('hex').slice(0, 12) };
  fs.writeFileSync(path.join(source, 'js/catalog.js'), `export const value=1;window.ASSET_MANIFEST=${JSON.stringify(manifest)};window.ASSET_VERSIONS=${JSON.stringify(versions)};`);
  assert.throws(() => copyWebBundle(destination, source), /Missing runtime game asset: assets\/compact-chunk.png/);
  assert.equal(fs.existsSync(destination), false);
  fs.writeFileSync(path.join(source, asset), content);
  copyWebBundle(destination, source);
  assert.deepEqual(fs.readFileSync(path.join(destination, asset)), content);
  fs.writeFileSync(path.join(source, asset), Buffer.alloc(content.length));
  assert.throws(() => copyWebBundle(destination, source), /Runtime game asset differs from its original size\/hash/);
  assert.deepEqual(fs.readFileSync(path.join(destination, asset)), content);
});

test('staging rejects missing manifest icons and dependencies outside staged directories', (t) => {
  const { source } = bundleFixture(t);
  fs.writeFileSync(path.join(source, 'manifest.webmanifest'), JSON.stringify({ icons: [{ src: 'assets/missing.png' }] }));
  assert.throws(() => validateWebBundle(source), /Missing web resource referenced by manifest.webmanifest/);
  fs.writeFileSync(path.join(source, 'manifest.webmanifest'), '{}');
  fs.writeFileSync(path.join(source, 'not-packaged.js'), 'export const value = 1;');
  fs.writeFileSync(path.join(source, 'js/app.js'), 'import "../not-packaged.js";');
  assert.throws(() => validateWebBundle(source), /Missing web resource referenced by js\/app.js/);
});

test('the captured game fonts are local and include Vietnamese subsets', () => {
  const game = fs.readFileSync(new URL('../index.html', import.meta.url), 'utf8');
  const admin = fs.readFileSync(new URL('../admin.html', import.meta.url), 'utf8');
  const css = fs.readFileSync(new URL('../../web/styles/public-fonts.css', import.meta.url), 'utf8');
  assert.match(game, /styles\/public-fonts.css/);
  assert.match(admin, /styles\/public-fonts.css/);
  assert.doesNotMatch(game + admin + css, /https?:\/\/fonts\.(?:googleapis|gstatic)\.com/);
  assert.match(css, /font-family: 'Noto Serif'/);
  assert.match(css, /font-family: 'Roboto'/);
  assert.match(css, /U\+1EA0-1EF9/);
  const urls = new Set([...css.matchAll(/url\(([^)]+)\)/g)].map((match) => match[1]));
  assert.equal(urls.size, 17);
  for (const url of urls) assert.equal(fs.readFileSync(new URL(`../../web/styles/${url}`, import.meta.url)).subarray(0, 4).toString(), 'wOF2');
});

test('staging verifies runtime sprite sizes and hashes and detects a newly used retired family', (t) => {
  const { source } = bundleFixture(t);
  const content = fs.readFileSync(path.join(source, 'assets/website/logo.png'));
  const manifest = { 'assets/website/logo.png': content.length, 'assets/sprites/novice/retired.png': 100 };
  const versions = { 'assets/website/logo.png': createHash('sha256').update(content).digest('hex').slice(0, 12) };
  const metadata = `window.ASSET_MANIFEST = ${JSON.stringify(manifest)};\nwindow.ASSET_VERSIONS = ${JSON.stringify(versions)};`;
  fs.writeFileSync(path.join(source, 'js/app.js'), metadata);
  assert.doesNotThrow(() => validateWebBundle(source));
  fs.writeFileSync(path.join(source, 'assets/website/logo.png'), Buffer.alloc(content.length));
  assert.throws(() => validateWebBundle(source), /Runtime game asset differs from its original size\/hash/);
  fs.writeFileSync(path.join(source, 'assets/website/logo.png'), content);
  fs.writeFileSync(path.join(source, 'js/app.js'), `${metadata}\nconst spriteFamily = 'assets/sprites/' + 'novice/';`);
  assert.throws(() => validateWebBundle(source), /Missing runtime game asset: assets\/sprites\/novice\/retired.png/);
});

test('staging accepts only the five reviewed PNG checksum repairs with their original pixel payload', (t) => {
  const { source } = bundleFixture(t);
  for (const [asset, hashes] of Object.entries(capturedPngCrcRepairs)) {
    const repaired = repairPngCrc(fs.readFileSync(new URL(`../../web/${asset}`, import.meta.url)));
    const captured = Buffer.from(repaired);
    for (let offset = 8; offset < captured.length;) {
      const length = captured.readUInt32BE(offset);
      captured.writeUInt32BE(0xffffffff, offset + 8 + length);
      offset += 12 + length;
    }
    assert.equal(createHash('sha256').update(captured).digest('hex'), hashes.capturedSha256);
    const file = path.join(source, asset);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    const setVersion = (version) => fs.writeFileSync(path.join(source, 'js/app.js'),
      `window.ASSET_MANIFEST = ${JSON.stringify({ [asset]: repaired.length })};\nwindow.ASSET_VERSIONS = ${JSON.stringify({ [asset]: version })};`);
    for (const version of [hashes.capturedSha256, hashes.repairedSha256]) {
      setVersion(version.slice(0, 12));
      fs.writeFileSync(file, captured);
      assert.throws(() => validateWebBundle(source), /invalid chunk checksums: .*Run node scripts\/repair-captured-png-crc\.mjs --repair before packaging\./);
      fs.writeFileSync(file, repaired);
      assert.doesNotThrow(() => validateWebBundle(source), asset);
    }
    const changedPixels = Buffer.from(repaired);
    for (let offset = 8; offset < changedPixels.length; offset += 12 + changedPixels.readUInt32BE(offset)) {
      if (changedPixels.toString('ascii', offset + 4, offset + 8) !== 'IDAT') continue;
      changedPixels[offset + 8] ^= 1;
      break;
    }
    fs.writeFileSync(file, repairPngCrc(changedPixels));
    assert.throws(() => validateWebBundle(source), /Runtime game asset differs from its original size\/hash/);
    fs.writeFileSync(file, repaired);
    setVersion('unreviewed');
    assert.throws(() => validateWebBundle(source), /Runtime game asset differs from its original size\/hash/);
  }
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
  assert.match(pc, /\/ready/);
  assert.match(pc, /Check DATABASE_URL and the server log/);
});

test('server deployment embeds its own SQL source and builds from the independent repository', () => {
  const sql = fs.readFileSync(new URL('../../database.sql', import.meta.url), 'utf8');
  assert.match(sql, /-- BEGIN PIXEL/);
  assert.match(sql, /\$pixel_seed_game_data\$/);
  const database = fs.readFileSync(new URL('../../src/database.rs', import.meta.url), 'utf8');
  assert.match(database, /include_str!\("\.\.\/database\.sql"\)/);
  const buildAll = fs.readFileSync(new URL('../../scripts/build-all.sh', import.meta.url), 'utf8');
  assert.doesNotMatch(buildAll, /cp[^\n]*(?:data\/[^\n]*\.json|migrations\/\*\.sql)/);

  const dockerfile = fs.readFileSync(new URL('../../Dockerfile', import.meta.url), 'utf8');
  assert.match(dockerfile, /^COPY Cargo\.toml Cargo\.lock database\.sql \.\//m);
  assert.match(dockerfile, /^COPY src \.\/src$/m);
  assert.match(dockerfile, /COPY --chown=10001:10001 web\/ \/app\/web\//);
  assert.doesNotMatch(dockerfile, /^COPY[^\n]*tutienpixel\//m);
  assert.match(dockerfile, /HEALTHCHECK[^\n]*\\\n\s+CMD curl[^\n]*\/ready/);
  assert.match(dockerfile, /USER 10001:10001/);
  assert.doesNotMatch(dockerfile, /^COPY[^\n]*(?:data\/[^\n]*\.json|migrations)/m);

  const ignore = fs.readFileSync(new URL('../../Dockerfile.dockerignore', import.meta.url), 'utf8');
  assert.match(ignore, /^data$/m);
  assert.match(ignore, /\*\*\/\.secrets/);
  const entrypoint = fs.readFileSync(new URL('../../deploy/entrypoint.sh', import.meta.url), 'utf8');
  assert.doesNotMatch(entrypoint, /for name in|\.json|seed_dir/);

  const compose = fs.readFileSync(new URL('../../compose.yaml', import.meta.url), 'utf8');
  assert.match(compose, /context: \.(?:\r?\n|$)/);
  assert.match(compose, /dockerfile: Dockerfile(?:\r?\n|$)/);
  assert.match(compose, /condition: service_healthy/);
  assert.match(compose, /pixel-runtime-data:\/app\/data/);
  assert.match(compose, /postgres-data:\/var\/lib\/postgresql\/data/);
});
