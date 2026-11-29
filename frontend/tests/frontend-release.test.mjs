import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { brotliDecompressSync, gunzipSync } from 'node:zlib';
import { build, loadConfigFromFile } from 'vite';
import { frontendReleasePlugin, precompressEmittedFiles, releaseManifestName, verifyReleaseManifest, writeReleaseManifest } from '../../scripts/frontend-release.mjs';

function fixture(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'frontend-release-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const files = {
    'index.html': '<meta name="game2-frontend-release" content="1"><script type="module" src="/js/app.js"></script>',
    'admin.html': '<meta name="game2-frontend-release" content="1"><script type="module" src="/js/admin.js"></script>',
    'js/app.js': 'import "./shared-aabbccdd.js";',
    'js/admin.js': 'import "./shared-aabbccdd.js";',
    'js/shared-aabbccdd.js': 'export const value = "one";',
    'styles/theme.css': 'body { color: black; }',
  };
  const write = (name, text) => {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), text);
  };
  for (const [name, value] of Object.entries(files)) write(name, value);
  return {
    root, write,
    seal: () => writeReleaseManifest(root, Object.keys(files).filter((name) => !name.startsWith('styles/')), { extraPaths: ['styles'] }),
  };
}

test('release inventory is deterministic and covers emitted files and server-owned styles', (t) => {
  const bundle = fixture(t);
  const first = bundle.seal();
  assert.deepEqual(bundle.seal(), first);
  assert.equal(first.files.length, 6);
  assert.equal(first.releaseSha256.length, 64);
  assert.deepEqual(verifyReleaseManifest(bundle.root, { required: true }), first);
  assert.ok(first.files.some((file) => file.path === 'styles/theme.css'));
  // Old hashed chunks may be retained for connected clients and rollback, but
  // must never silently become part of the new release's inventory.
  bundle.write('js/retained-old-build.js', 'old release');
  assert.deepEqual(verifyReleaseManifest(bundle.root), first);
});

test('precompression preserves originals, excludes art and inventories exact compressed bytes', (t) => {
  const bundle = fixture(t);
  const largeScript = 'window.releasePayload = "repeatable payload";\n'.repeat(128);
  const emittedCss = '.map { color: #112233; background: #445566; }\n'.repeat(96);
  bundle.write('js/large.js', largeScript);
  bundle.write('assets/emitted.css', emittedCss);
  bundle.write('assets/picture.webp', 'art payload'.repeat(512));
  bundle.write('styles/theme.css', emittedCss); // Excluded unless explicitly inventoried via extraPaths.
  const outputFiles = [
    'index.html', 'admin.html', 'js/app.js', 'js/admin.js',
    'js/shared-aabbccdd.js', 'js/large.js', 'assets/emitted.css', 'assets/picture.webp',
  ];
  const compressed = precompressEmittedFiles(bundle.root, outputFiles);
  assert.deepEqual(compressed, [
    'assets/emitted.css.br', 'assets/emitted.css.gz', 'js/large.js.br', 'js/large.js.gz',
  ]);
  for (const [name, original] of [['js/large.js', largeScript], ['assets/emitted.css', emittedCss]]) {
    const bytes = Buffer.from(original);
    assert.deepEqual(fs.readFileSync(path.join(bundle.root, name)), bytes);
    for (const [extension, decode] of [['br', brotliDecompressSync], ['gz', gunzipSync]]) {
      const encoded = fs.readFileSync(path.join(bundle.root, name + '.' + extension));
      assert.ok(encoded.length < bytes.length);
      assert.deepEqual(decode(encoded), bytes);
    }
  }
  for (const name of ['assets/picture.webp', 'styles/theme.css']) {
    assert.equal(fs.existsSync(path.join(bundle.root, name + '.br')), false);
    assert.equal(fs.existsSync(path.join(bundle.root, name + '.gz')), false);
  }
  const manifest = writeReleaseManifest(bundle.root, [...outputFiles, ...compressed], { extraPaths: ['styles'] });
  assert.ok(compressed.every((name) => manifest.files.some((entry) => entry.path === name)));
  assert.deepEqual(verifyReleaseManifest(bundle.root), manifest);
  bundle.write('js/large.js.br', 'corrupted compressed response');
  assert.throws(() => verifyReleaseManifest(bundle.root), /Frontend release integrity mismatch: js\/large\.js\.br/);
});

test('explicit styles CSS is precompressed, inventoried and cleaned without changing original CSS', (t) => {
  const bundle = fixture(t);
  const css = '.scene { background: #123456; color: #abcdef; }\n'.repeat(128);
  bundle.write('styles/theme.css', css);
  bundle.write('styles/nested/panel.css', css + '.panel { opacity: 1; }');
  bundle.write('styles/legacy.js', 'window.old = "legacy";\n'.repeat(128));
  bundle.write('styles/art.webp', 'unchanged art'.repeat(256));
  bundle.write('js/legacy.js', 'window.old = "legacy";\n'.repeat(128));
  bundle.write('styles/removed.css.br', 'orphan brotli from removed CSS');
  bundle.write('styles/removed.css.gz', 'orphan gzip from removed CSS');
  const output = ['index.html', 'admin.html', 'js/app.js', 'js/admin.js', 'js/shared-aabbccdd.js'];
  const compressed = precompressEmittedFiles(bundle.root, output, { extraPaths: ['styles'] });
  assert.deepEqual(compressed, ['styles/nested/panel.css.br', 'styles/nested/panel.css.gz', 'styles/theme.css.br', 'styles/theme.css.gz']);
  assert.equal(fs.readFileSync(path.join(bundle.root, 'styles/theme.css'), 'utf8'), css);
  for (const name of ['styles/theme.css', 'styles/nested/panel.css']) {
    const original = fs.readFileSync(path.join(bundle.root, name));
    assert.deepEqual(brotliDecompressSync(fs.readFileSync(path.join(bundle.root, name + '.br'))), original);
    assert.deepEqual(gunzipSync(fs.readFileSync(path.join(bundle.root, name + '.gz'))), original);
  }
  for (const name of ['styles/legacy.js', 'styles/art.webp', 'js/legacy.js', 'styles/removed.css']) {
    for (const extension of ['br', 'gz']) assert.equal(fs.existsSync(path.join(bundle.root, name + '.' + extension)), false);
  }
  const manifest = writeReleaseManifest(bundle.root, [...output, ...compressed], { extraPaths: ['styles'] });
  assert.ok(compressed.every((name) => manifest.files.some((file) => file.path === name)));
  assert.deepEqual(verifyReleaseManifest(bundle.root), manifest);
  bundle.write('styles/theme.css.gz', 'corrupt');
  assert.throws(() => verifyReleaseManifest(bundle.root), /Frontend release integrity mismatch: styles\/theme\.css\.gz/);
  bundle.write('styles/theme.css', 'body {}');
  precompressEmittedFiles(bundle.root, output, { extraPaths: ['styles'] });
  for (const extension of ['br', 'gz']) assert.equal(fs.existsSync(path.join(bundle.root, 'styles/theme.css.' + extension)), false);
  assert.equal(fs.readFileSync(path.join(bundle.root, 'styles/theme.css'), 'utf8'), 'body {}');
});

test('precompression uses the 1KiB threshold and removes stale sidecars when output shrinks', (t) => {
  const bundle = fixture(t);
  bundle.write('js/app.js', 'x'.repeat(1024));
  bundle.write('assets/small.css', 'x'.repeat(1023));
  assert.deepEqual(precompressEmittedFiles(bundle.root, ['js/app.js', 'assets/small.css']), ['js/app.js.br', 'js/app.js.gz']);
  assert.equal(fs.existsSync(path.join(bundle.root, 'assets/small.css.br')), false);
  bundle.write('js/app.js', 'window.small = true;');
  assert.deepEqual(precompressEmittedFiles(bundle.root, ['js/app.js']), []);
  for (const extension of ['br', 'gz']) assert.equal(fs.existsSync(path.join(bundle.root, 'js/app.js.' + extension)), false);
  assert.equal(fs.readFileSync(path.join(bundle.root, 'js/app.js'), 'utf8'), 'window.small = true;');
});

test('precompression never stores responses larger than the original', (t) => {
  const bundle = fixture(t);
  // Deterministic pseudorandom bytes avoid an entropy-dependent fixture.
  let seed = 0x12345678;
  const noise = Buffer.alloc(1024);
  for (let index = 0; index < noise.length; index++) {
    seed ^= seed << 13;
    seed ^= seed >>> 17;
    seed ^= seed << 5;
    noise[index] = seed & 0xff;
  }
  bundle.write('js/app.js', noise);
  bundle.write('js/app.js.br', 'stale');
  bundle.write('js/app.js.gz', 'stale');
  assert.deepEqual(precompressEmittedFiles(bundle.root, ['js/app.js']), []);
  assert.deepEqual(fs.readFileSync(path.join(bundle.root, 'js/app.js')), noise);
  for (const extension of ['br', 'gz']) assert.equal(fs.existsSync(path.join(bundle.root, 'js/app.js.' + extension)), false);
});

for (const changed of ['index.html', 'js/app.js', 'js/shared-aabbccdd.js', 'styles/theme.css']) {
  test(`release verification rejects mixed or changed ${changed}`, (t) => {
    const bundle = fixture(t);
    bundle.seal();
    bundle.write(changed, 'bytes copied from a different release');
    assert.throws(() => verifyReleaseManifest(bundle.root), /Frontend release integrity mismatch/);
  });
}

test('new marked bundles require the manifest and missing chunks fail closed', (t) => {
  const bundle = fixture(t);
  assert.throws(() => verifyReleaseManifest(bundle.root), /Missing frontend release manifest/);
  bundle.seal();
  fs.unlinkSync(path.join(bundle.root, 'js/shared-aabbccdd.js'));
  assert.throws(() => verifyReleaseManifest(bundle.root), /Missing or unsafe frontend release file/);
});

test('manifest digest tampering, unsafe paths and symlinks are rejected', (t) => {
  const bundle = fixture(t);
  const manifest = bundle.seal();
  const modified = structuredClone(manifest);
  modified.files[0].sha256 = '0'.repeat(64);
  bundle.write(releaseManifestName, JSON.stringify(modified));
  assert.throws(() => verifyReleaseManifest(bundle.root), /Invalid frontend release manifest/);
  assert.throws(() => writeReleaseManifest(bundle.root, ['../index.html', 'admin.html']), /Unsafe frontend release path/);
  fs.symlinkSync('shared-aabbccdd.js', path.join(bundle.root, 'js/link.js'));
  assert.throws(() => writeReleaseManifest(bundle.root, ['index.html', 'admin.html', 'js/link.js']), /cannot be symlinks/);
});

test('legacy unmarked bundles remain readable while release gates can require an inventory', (t) => {
  const bundle = fixture(t);
  bundle.write('index.html', '<script type="module" src="/js/app.js"></script>');
  bundle.write('admin.html', '<script type="module" src="/js/admin.js"></script>');
  assert.equal(verifyReleaseManifest(bundle.root), null);
  assert.throws(() => verifyReleaseManifest(bundle.root, { required: true }), /Missing frontend release manifest/);
});

test('production config uses hex hashes for main assets and worker chunks', async () => {
  const configuration = await loadConfigFromFile(
    { command: 'build', mode: 'production' },
    fileURLToPath(new URL('../vite.config.ts', import.meta.url)),
  );
  assert.ok(configuration);
  const output = configuration.config.build.rollupOptions.output;
  const workerOutput = configuration.config.worker.rollupOptions.output;
  assert.equal(output.hashCharacters, 'hex');
  assert.equal(workerOutput.hashCharacters, 'hex');
  assert.match(output.chunkFileNames, /\[hash\]/);
  assert.match(output.assetFileNames, /\[hash\]/);
  assert.match(workerOutput.entryFileNames, /\[hash\]/);
  assert.match(workerOutput.chunkFileNames, /\[hash\]/);
});

test('Vite emits hash-pinned runtime imports, stable entrypoints and diagnostic aliases', async (t) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'frontend-vite-release-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const files = {
    'index.html': '<script type="module" src="/game.js"></script>',
    'admin.html': '<script type="module" src="/admin.js"></script>',
    'game.js': 'import { value } from "./shared.js"; window.value = value; window.lazy = () => import("./lazy.js"); window.worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });',
    'admin.js': 'import { value } from "./shared.js"; window.adminValue = value;',
    'shared.js': 'export const value = "' + 'shared-payload-'.repeat(256) + '";',
    'lazy.js': 'export const value = "lazy";',
    'worker.js': 'self.onmessage = () => self.postMessage("done");',
    'public/styles/theme.css': 'body { color: black; }\n'.repeat(128),
  };
  for (const [name, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), text);
  }
  const directory = path.join(root, 'dist');
  await build({
    root, configFile: false, logLevel: 'silent',
    plugins: [frontendReleasePlugin({ extraPaths: ['styles'], stableAliases: [{ name: 'shared', fileName: 'js/shared.js' }] })],
    worker: { format: 'es', rollupOptions: { output: { hashCharacters: 'hex', entryFileNames: 'js/workers/[name]-[hash].js' } } },
    build: {
      outDir: directory,
      rollupOptions: {
        input: { game: path.join(root, 'index.html'), admin: path.join(root, 'admin.html') },
        output: {
          hashCharacters: 'hex',
          entryFileNames: 'js/[name].js',
          chunkFileNames: 'js/[name]-[hash].js',
          manualChunks: { shared: [path.join(root, 'shared.js')] },
        },
      },
    },
  });
  const manifest = verifyReleaseManifest(directory, { required: true });
  assert.ok(manifest.files.some((file) => file.path === 'styles/theme.css.br'));
  assert.ok(manifest.files.some((file) => file.path === 'styles/theme.css.gz'));
  const themeCss = fs.readFileSync(path.join(directory, 'styles/theme.css'));
  assert.deepEqual(brotliDecompressSync(fs.readFileSync(path.join(directory, 'styles/theme.css.br'))), themeCss);
  assert.deepEqual(gunzipSync(fs.readFileSync(path.join(directory, 'styles/theme.css.gz'))), themeCss);
  const compressedScripts = manifest.files.filter((file) => /\.js\.(?:br|gz)$/.test(file.path));
  assert.ok(compressedScripts.length >= 2);
  for (const file of compressedScripts) {
    const original = fs.readFileSync(path.join(directory, file.path.replace(/\.(?:br|gz)$/, '')));
    const encoded = fs.readFileSync(path.join(directory, file.path));
    assert.deepEqual(file.path.endsWith('.br') ? brotliDecompressSync(encoded) : gunzipSync(encoded), original);
  }
  assert.ok(manifest.files.some((file) => /^js\/shared-[a-f0-9]{8}\.js$/.test(file.path)));
  assert.ok(manifest.files.some((file) => /^js\/lazy-[a-f0-9]{8}\.js$/.test(file.path)));
  assert.ok(manifest.files.some((file) => /^js\/workers\/worker-[a-f0-9]{8}\.js$/.test(file.path)));
  for (const entry of ['game', 'admin']) {
    const source = fs.readFileSync(path.join(directory, `js/${entry}.js`), 'utf8');
    assert.match(source, /shared-[a-f0-9]{8}\.js/);
    assert.doesNotMatch(source, /["']\.\/shared\.js["']/);
  }
  const alias = fs.readFileSync(path.join(directory, 'js/shared.js'), 'utf8');
  assert.match(alias, /^export \* from "\.\/shared-[a-f0-9]{8}\.js";/);
  const html = fs.readFileSync(path.join(directory, 'index.html'), 'utf8');
  assert.match(html, /name="game2-frontend-release"/);
  assert.match(html, /src="\/js\/game\.js"/);
});
