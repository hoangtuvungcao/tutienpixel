import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const here = new URL('.', import.meta.url);
const read = (name) => readFileSync(new URL(name, here), 'utf8');
const run = (name, ...args) => spawnSync('sh', [fileURLToPath(new URL(name, here)), ...args], { encoding: 'utf8' });

test('backup is validated before atomic no-clobber publish', () => {
  const source = read('backup-compose-db.sh');
  assert.match(source, /docker compose exec -T postgres/);
  assert.match(source, /--format=custom --no-owner --no-acl/);
  assert.match(source, /pg_restore --list/);
  assert.match(source, /ln "\$temporary" "\$destination"/);
  assert.match(source, /chmod 600/);

  const missingArgs = run('backup-compose-db.sh');
  assert.equal(missingArgs.status, 2);
  const existingDestination = run('backup-compose-db.sh', fileURLToPath(new URL('backup-compose-db.sh', here)));
  assert.equal(existingDestination.status, 2);
  assert.match(existingDestination.stderr, /Refusing to overwrite/);
});

test('restore rehearsal can only target a new database in an isolated disposable container', () => {
  const source = read('restore-rehearsal.sh');
  assert.match(source, /--network none/);
  assert.match(source, /--memory 512m/);
  assert.match(source, /--tmpfs \/var\/lib\/postgresql\/data/);
  assert.match(source, /restore_rehearsal_target/);
  assert.match(source, /SELECT EXISTS/);
  assert.match(source, /createdb --username restore_rehearsal restore_rehearsal_target/);
  assert.match(source, /pg_restore --exit-on-error --no-owner --no-acl/);
  assert.match(source, /docker rm --force/);
  assert.doesNotMatch(source, /docker compose|DATABASE_URL|--publish/);

  const missingArgs = run('restore-rehearsal.sh');
  assert.equal(missingArgs.status, 2);
  const missingArchive = run('restore-rehearsal.sh', '/path/that/does/not/exist.dump');
  assert.equal(missingArchive.status, 2);
});

test('Android Release signing is environment-only and fails closed without credentials', () => {
  const gradle = read('../mobile/android/app/build.gradle');
  for (const key of [
    'ANDROID_KEYSTORE_PATH',
    'ANDROID_KEYSTORE_PASSWORD',
    'ANDROID_KEY_ALIAS',
    'ANDROID_KEY_PASSWORD',
  ]) assert.ok(gradle.includes(key), `missing ${key}`);
  assert.match(gradle, /gradle\.taskGraph\.whenReady/);
  assert.match(gradle, /releaseArtifactTask && !androidReleaseSigningConfigured/);
  assert.match(gradle, /Android Release packaging requires/);
  assert.doesNotMatch(gradle, /storePassword\s+['"]/);
});
