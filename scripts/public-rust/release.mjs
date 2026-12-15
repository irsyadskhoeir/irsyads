import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { sourceManifest } from './paths.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const manifestName = 'release-manifest.json';
const applications = {
  website: ['irsyadskhoeir-institutional-website-staging', 'dist', 'website-edge'],
  portfolio: ['irsyadskhoeir-professional-portfolio-staging', 'build-rust-edge/assets', 'portfolio-edge'],
};
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const signature = bytes => ({ size: bytes.length, sha256: sha256(bytes) });
const manifestPath = 'build-rust-edge/manifest.json';

function readFile(directory, path) {
  let location = directory;
  const segments = path.split('/');
  for (const [index, segment] of segments.entries()) {
    assert.match(segment, /^[\w.-]+$/);
    assert.ok(segment !== '.' && segment !== '..', 'Invalid path: ' + path);
    location = join(location, segment);
    const stat = lstatSync(location);
    assert.ok(index < segments.length - 1 ? stat.isDirectory() : stat.isFile(), 'Not a regular release path: ' + path);
  }
  return readFileSync(location);
}

function listFiles(directory, prefix = '') {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    const path = prefix + entry.name;
    if (entry.isDirectory()) {
      const children = listFiles(join(directory, entry.name), path + '/');
      assert.ok(children.length, 'Unexpected empty directory: ' + path);
      return children;
    }
    assert.ok(entry.isFile(), 'Not a regular release file: ' + path);
    return [path];
  });
}

function getApplication(directory, app) {
  const [name, assets, edge] = applications[app];
  const config = JSON.parse(readFile(directory, 'wrangler.jsonc'));
  assert.deepEqual(Object.keys(config).sort(), [
    '$schema', 'assets', 'compatibility_date', 'main', 'name', 'preview_urls', 'workers_dev',
  ], 'Unexpected staging configuration');
  assert.equal(config.name, name);
  assert.equal(config.main, 'cloudflare/worker.mjs');
  assert.equal(config.workers_dev, false);
  assert.equal(config.preview_urls, false);
  assert.deepEqual(config.assets, {
    directory: './' + assets, binding: 'ASSETS', run_worker_first: true,
    html_handling: 'none', not_found_handling: 'none',
  });

  const manifest = readFile(directory, manifestPath);
  const entries = JSON.parse(manifest);
  const required = new Set([
    'cloudflare/worker.mjs', 'wrangler.jsonc', assets + '/index.html',
    'build-rust-edge/' + edge + '.js', 'build-rust-edge/' + edge + '_bg.wasm',
  ]);
  const collected = Object.entries(entries).map(([path, expected]) => {
    assert.ok(required.delete(path) || path.startsWith(assets + '/'), 'Unapproved package file: ' + path);
    const bytes = readFile(directory, path);
    assert.deepEqual(signature(bytes), expected, 'Build manifest mismatch: ' + path);
    return [path, bytes];
  });
  assert.equal(required.size, 0, 'Package is missing required inputs');
  return [[manifestPath, manifest], ...collected];
}

function collect(directory) {
  return [
    [sourceManifest, readFile(directory, sourceManifest)],
    ...Object.keys(applications).flatMap(app => {
      const prefix = 'apps/' + app + '/';
      return getApplication(join(directory, 'apps', app), app).map(([path, bytes]) => [prefix + path, bytes]);
    }),
  ].sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0);
}

function describe(commit, files) {
  assert.match(commit, /^[0-9a-f]{40}$/);
  return { commit, files: Object.fromEntries(files.map(([path, bytes]) => [path, signature(bytes)])) };
}

function verify(directory, expectedHash) {
  assert.ok(lstatSync(directory).isDirectory(), 'Release root must be a directory');
  const manifest = readFile(directory, manifestName);
  const hash = sha256(manifest);
  if (expectedHash) assert.equal(hash, expectedHash.toLowerCase(), 'Unexpected release manifest SHA-256');
  const saved = JSON.parse(manifest);
  const collected = collect(directory);
  assert.deepEqual(saved, describe(saved.commit, collected), 'Release manifest mismatch');
  assert.deepEqual(listFiles(directory).sort(), [manifestName, ...Object.keys(saved.files)].sort(), 'Unexpected release files');
  console.log('Verified ' + collected.length + ' release files. Commit ' + saved.commit + '. Release manifest SHA-256 ' + hash);
  return hash;
}

const [command, directory, expectedHash] = process.argv.slice(2);
if (!directory || !['create', 'verify'].includes(command) || (command === 'create' && expectedHash)) {
  throw new Error('Usage: node scripts/public-rust/release.mjs create <new directory> | verify <directory> [manifest SHA-256]');
}
const output = resolve(directory);
if (command === 'create') {
  execFileSync(process.execPath, ['scripts/public-rust/verify-source.mjs', '--tracked'], { cwd: root, stdio: 'inherit' });
  const commit = execFileSync('git', ['rev-parse', '--verify', 'HEAD'], { cwd: root, encoding: 'utf8' }).trim();
  const files = collect(root);
  const description = describe(commit, files);
  mkdirSync(output);
  for (const [path, bytes] of files) {
    const destination = join(output, path);
    mkdirSync(dirname(destination), { recursive: true });
    writeFileSync(destination, bytes, { flag: 'wx' });
  }
  writeFileSync(join(output, manifestName), JSON.stringify(description, null, 2) + '\n', { flag: 'wx' });
}
verify(output, expectedHash);

