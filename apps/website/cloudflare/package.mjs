import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const app = fileURLToPath(new URL('../', import.meta.url));
const assets = join(app, 'dist');
const output = join(app, 'build-rust-edge');
const target = resolve(app, process.env.CARGO_TARGET_DIR ?? '../../target/website');
const env = { ...process.env, CARGO_TARGET_DIR: target, CARGO_NET_OFFLINE: 'true', TRUNK_SKIP_VERSION_CHECK: 'true' };
const run = (name, args) => execFileSync(name, args, { cwd: app, env, stdio: 'inherit' });

run('trunk', ['build', '--offline', '--locked', '--release']);
run('cargo', ['build', '--offline', '--locked', '--release', '--target', 'wasm32-unknown-unknown', '--bin', 'edge-website']);
mkdirSync(output, { recursive: true });
run('wasm-bindgen', [
  join(target, 'wasm32-unknown-unknown', 'release', 'edge-website.wasm'),
  '--target', 'web', '--no-typescript', '--out-dir', output, '--out-name', 'website-edge',
]);

const required = new Set([
  'index.html',
  'mascots/irsyads-wizard-owl.webp',
  'mascots/page-mascot/owl-directions.webp',
  'mascots/page-mascot/owl-reactions.webp',
]);
const generated = [
  /^irsyads-website-[a-f0-9]+\.js$/,
  /^irsyads-website-[a-f0-9]+_bg\.wasm$/,
  /^irsyads-[a-f0-9]+\.css$/,
  /^interface-[a-f0-9]+\.css$/,
];
const buildInternals = new Set(['.assetsignore', '.stage', '.trunk-lock']);

function staticFiles(directory, prefix = '') {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    if (!prefix && buildInternals.has(entry.name)) return [];
    const name = prefix + entry.name;
    if (entry.isDirectory() && ['mascots', 'mascots/page-mascot'].includes(name)) {
      return staticFiles(join(directory, entry.name), name + '/');
    }
    if (!entry.isFile() || !required.has(name) && !generated.some(pattern => pattern.test(name))) {
      throw new Error('Unexpected website asset: ' + name);
    }
    return [name];
  });
}

const files = staticFiles(assets).sort();
if ([...required].some(name => !files.includes(name)) ||
    generated.some(pattern => files.filter(name => pattern.test(name)).length !== 1)) {
  throw new Error('Incomplete website release');
}
const shell = readFileSync(join(assets, 'index.html'), 'utf8');
for (const file of files.filter(name => generated.some(pattern => pattern.test(name)))) {
  if (!shell.includes('/' + file)) throw new Error('Missing shell reference: ' + file);
}
if (shell.includes('__TRUNK_ADDRESS__') || shell.includes('/.well-known/trunk/ws')) {
  throw new Error('Unexpected live reload client in the release');
}
const manifest = {};
for (const name of [
  ...files.map(file => 'dist/' + file),
  'cloudflare/worker.mjs',
  'wrangler.jsonc',
  'build-rust-edge/website-edge.js',
  'build-rust-edge/website-edge_bg.wasm',
]) {
  const content = readFileSync(join(app, name));
  if (!content.length || content.length > 25 * 1024 * 1024 ||
      name.endsWith('.wasm') && !WebAssembly.validate(content)) {
    throw new Error('Invalid or oversize package input: ' + name);
  }
  manifest[name] = { size: content.length, sha256: createHash('sha256').update(content).digest('hex') };
}

writeFileSync(join(assets, '.assetsignore'), '.trunk-lock\n.stage/\n');
writeFileSync(join(output, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
console.log('Website Cloudflare candidate: ' + Object.keys(manifest).length + ' verified files');
