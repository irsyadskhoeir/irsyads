import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { lstatSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { contentFiles, sourceFiles, sourceManifest } from './paths.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const binarySignatures = {
  '.webp': data => data.subarray(0, 4).toString() === 'RIFF' && data.subarray(8, 12).toString() === 'WEBP',
  '.woff2': data => data.subarray(0, 4).toString() === 'wOF2',
  '.ttf': data => ['00010000', '4f54544f', '74727565'].includes(data.subarray(0, 4).toString('hex')),
};
const credentialRules = [
  ['private key', /-----BEGIN (?:[A-Z0-9 ]+ )?PRIVATE KEY-----/i],
  ['token', /\b(?:gh[pousr]_[\w]{30,}|github_pat_[\w]{45,}|(?:AKIA|ASIA)[A-Z0-9]{16}|AIza[\w-]{35}|sb_secret_[\w-]{16,}|xox[baprs]-[\w-]{15,}|sk-(?:proj-)?[\w-]{28,})\b/],
  ['JWT', /\beyJ[\w-]{4,}\.eyJ[\w-]{4,}\.[\w-]{16,}\b/],
  ['credential in URL', /\b(?:postgres(?:ql)?|mysql|mongodb(?:\+srv)?|redis|https?):\/\/[^@\s/"<>:]+:[^@\s/"<>]+@/i],
  ['operational credential', /\b(?:CLOUDFLARE_ACCOUNT_ID|CLOUDFLARE_API_TOKEN|SUPABASE_SERVICE_ROLE_KEY|DATABASE_URL|[A-Z0-9_]*(?:SECRET_KEY|API_KEY|ACCESS_TOKEN|PASSWORD))\s*["']?\s*[:=]\s*["']?[A-Za-z0-9._/+~=-]{12,}/],
  ['document identifier', /\b(?:NIK|NPWP)\b\s*[:=]?\s*\d{9,}/i],
];
const contactFiles = /\.(?:rs|html|jsonc?|toml|css|svg|md)$/;
const approvedEmail = new Set([
  'hello@irsyads.com', 'irsyad@irsyads.com', 'admin@irsyads.com', 'irsyadskhoeir@gmail.com',
  'nama@email.com', 'name@email.com', 'name@example.com', 'siti@example.org', 'alex@example.org',
]);
const contentExclusions = /https?:\/\/(?:localhost|127(?:\.\d{1,3}){3}|0\.0\.0\.0|10(?:\.\d{1,3}){3}|192\.168(?:\.\d{1,3}){2}|172\.(?:1[6-9]|2\d|3[01])(?:\.\d{1,3}){2})(?=[:/\s"'\x00]|$)|\/verify\/offline|Verify-Offline-|Verify-LAN-|MIN-(?:EN|ID|AR|ZH)-20261210|["']\/sertifikat\/|\.pdf(?:[?#]|["'])/i;
const photo = 'apps/portfolio/public/irsyad.webp';
const photoDigest = 'dde82cab336679f463dd4fceb998f3e4d31dde6b3b972e50726768849e7f53b6';

function inspect(path, bytes) {
  const ext = path.slice(path.lastIndexOf('.'));
  assert.ok(bytes.length > 0 && bytes.length < 5 * 1024 * 1024, 'Unexpected source size: ' + path);
  if (Object.hasOwn(binarySignatures, ext)) {
    assert.ok(binarySignatures[ext](bytes), 'Unexpected binary format: ' + path);
    if (path === photo) assert.equal(sha256(bytes), photoDigest, 'The exported portrait must match the approved image');
    return;
  }
  assert.ok(!bytes.includes(0), 'Unexpected binary content: ' + path);
  const text = bytes.toString('utf8');
  for (const [kind, pattern] of credentialRules) {
    assert.ok(!pattern.test(text), kind + ' in ' + path);
  }
  if (contactFiles.test(path)) {
    const addresses = text.match(/\b[A-Za-z0-9._%+-]+@(?:[A-Za-z0-9-]+\.)+[A-Za-z][A-Za-z0-9-]*\b/g) ?? [];
    assert.ok(addresses.every(address => approvedEmail.has(address.toLowerCase())), 'Unreviewed address in ' + path);
  }
  if (contentFiles.includes(path)) {
    assert.ok(!contentExclusions.test(text), 'Local verification or private document link in ' + path);
  }
  if (path === 'package-lock.json') {
    const { packages } = JSON.parse(text);
    for (const [name, info] of Object.entries(packages)) {
      if (!name) continue;
      assert.ok(info.resolved?.startsWith('https://registry.npmjs.org/') && info.integrity?.startsWith('sha'), 'Unpinned package: ' + name);
    }
  }
}

export function calculateManifest(directory) {
  return sourceFiles.filter(path => path !== sourceManifest).map(path => {
    const full = join(directory, path);
    assert.ok(lstatSync(full).isFile(), 'Non-regular source: ' + path);
    const bytes = readFileSync(full);
    inspect(path, bytes);
    return sha256(bytes) + '  ' + path + '\n';
  }).join('');
}

function verify() {
  const tracked = execFileSync('git', ['ls-files', '-z'], { cwd: root, encoding: 'utf8' }).split('\0').filter(Boolean).sort();
  assert.deepEqual(tracked, sourceFiles, 'Unexpected tracked source paths');
  const status = execFileSync('git', ['status', '--porcelain', '--untracked-files=no'], { cwd: root, encoding: 'utf8' });
  assert.equal(status, '', 'Tracked source has changed');
  const current = calculateManifest(root);
  const expected = readFileSync(join(root, sourceManifest), 'utf8');
  if (current !== expected) {
    const entries = new Set(expected.split('\n'));
    const changed = current.trimEnd().split('\n').filter(line => !entries.has(line)).map(line => line.slice(66));
    throw new Error('Source manifest mismatch' + (changed.length ? ' in ' + changed.join(', ') : ''));
  }
  console.log('Verified ' + tracked.length + ' tracked sources. Manifest SHA-256 ' + sha256(current));
}

if (process.argv.includes('--tracked')) verify();
