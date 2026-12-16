import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, renameSync, rmSync, unlinkSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildPrintDocument, checkStageContent, languages } from './content.mjs';

const app = fileURLToPath(new URL('../', import.meta.url));
const published = join(app, 'build-rust-edge');
const output = mkdtempSync(join(app, '.tmp-portfolio-package-'));
const assets = join(output, 'assets');
const target = resolve(app, process.env.CARGO_TARGET_DIR ?? '../../target/portfolio');
const env = { ...process.env, CARGO_TARGET_DIR: target, CARGO_NET_OFFLINE: 'true', TRUNK_SKIP_VERSION_CHECK: 'true' };
const run = (name, args) => execFileSync(name, args, { cwd: app, env, stdio: 'inherit' });
function removeManagedDirectory(path) {
  if (!existsSync(path)) return;
  const actual = realpathSync(path);
  if (dirname(actual) !== realpathSync(app) || !basename(actual).startsWith('.tmp-portfolio-package-')) {
    throw new Error('Unexpected portfolio build directory: ' + actual);
  }
  rmSync(actual, { recursive: true });
}

function publish() {
  const prior = join(app, '.tmp-portfolio-package-' + randomUUID());
  if (existsSync(published)) renameSync(published, prior);
  try {
    renameSync(output, published);
  } catch (error) {
    if (existsSync(prior)) renameSync(prior, published);
    throw error;
  }
  removeManagedDirectory(prior);
}

try {
  const source = readFileSync(join(app, 'index.html'), 'utf8');
  const localCopy = /<link data-trunk rel="copy-dir" href="public" data-target-path="\."\s*\/>/;
  if (!localCopy.test(source)) throw new Error('Expected the canonical local asset copy directive');
  const temporary = join(app, '.tmp-staging-index-' + randomUUID() + '.html');
  writeFileSync(temporary, source.replace(localCopy, ''), { flag: 'wx' });
  try {
    run('trunk', ['build', '--offline', '--locked', '--release', '--features', 'staging', '--dist', assets, basename(temporary)]);
  } finally {
    unlinkSync(temporary);
  }
  const stagedIndex = join(assets, basename(temporary));
  if (existsSync(stagedIndex)) renameSync(stagedIndex, join(assets, 'index.html'));

  const publicFiles = [
    'about/design.css', 'home/controls.css', 'favicon.svg', 'irsyads-mark.svg', 'irsyads-pen.svg', 'irsyad.webp',
    'fonts/inter.LICENSE', 'fonts/inter.woff2', 'fonts/newsreader.LICENSE', 'fonts/newsreader.woff2',
    ...languages.flatMap(lang => ['academic', 'resume', 'formal', 'profesional', 'minimalis']
      .map(format => 'cv-style/' + lang + '-' + format + '.css')),
  ];
  const sharedFiles = [
    ...['jakarta.ttf', 'jakarta-semibold.ttf', 'lpmq-isep-misbah.woff2', 'lpmq-msi-isyarat.woff2', 'playfair.ttf'].map(file => 'assets/font/' + file),
    'assets/img/latar/umum.webp',
    ...['academy', 'curriculum', 'letters', 'ruang', 'verify'].map(file => 'assets/img/cuplikan/' + file + '.webp'),
    ...['owl', 'cat', 'fox-ink'].flatMap(animal => ['directions', 'reactions'].map(frame => 'mascots/page-mascot/' + animal + '-' + frame + '.webp')),
    'mascots/irsyads-wizard-owl.webp',
    ...['jakarta.ttf', 'jakarta-semibold.ttf', 'playfair.ttf', 'Jakarta-OFL.txt', 'Playfair-OFL.txt'].map(file => 'fonts/' + file),
  ];
  for (const path of publicFiles) {
    const destination = join(assets, path);
    mkdirSync(dirname(destination), { recursive: true });
    copyFileSync(join(app, 'public', path), destination);
  }

  const shell = readFileSync(join(assets, 'index.html'), 'utf8');
  const js = shell.match(/\/(irsyads-portfolio-[a-f0-9]+\.js)\b/)?.[1];
  const wasm = shell.match(/\/(irsyads-portfolio-[a-f0-9]+_bg\.wasm)\b/)?.[1];
  if (!js || !wasm || /__TRUNK_ADDRESS__|\.well-known\/trunk\/ws/.test(shell)) {
    throw new Error('Expected one release frontend and no live reload client');
  }
  const bootstrap = 'import init from "/' + js + '"; await init({ module_or_path: "/' + wasm + '" });';
  const printFiles = [];
  mkdirSync(join(assets, 'print'), { recursive: true });
  for (const lang of languages) {
    for (const edition of ['tanpa-qr', 'dengan-qr']) {
      const path = 'print/' + lang + '-' + edition + '.html';
      writeFileSync(join(assets, path), await buildPrintDocument(lang, edition, bootstrap));
      printFiles.push(path);
    }
  }

  run('cargo', ['build', '--offline', '--locked', '--release', '--features', 'staging', '--target', 'wasm32-unknown-unknown', '--bin', 'edge-portfolio']);
  run('wasm-bindgen', [
    join(target, 'wasm32-unknown-unknown', 'release', 'edge-portfolio.wasm'), '--target', 'web',
    '--no-typescript', '--out-dir', output, '--out-name', 'portfolio-edge',
  ]);

  const allowed = new Set(['index.html', js, wasm, ...publicFiles, ...sharedFiles, ...printFiles]);
  const metadata = new Set(['.stage', '.trunk-lock', '.assetsignore']);
  const found = [];
  function inspect(relative = '') {
    for (const entry of readdirSync(join(assets, relative), { withFileTypes: true })) {
      if (!relative && metadata.has(entry.name)) continue;
      const path = relative + entry.name;
      if (entry.isDirectory() && [...allowed].some(name => name.startsWith(path + '/'))) inspect(path + '/');
      else if (entry.isFile() && allowed.has(path)) found.push(path);
      else throw new Error('Unexpected staging asset: ' + path);
    }
  }
  inspect();
  if (found.length !== allowed.size) throw new Error('Missing approved staging assets');
  const manifest = {};
  for (const path of [
    ...found.sort().map(file => 'build-rust-edge/assets/' + file),
    'cloudflare/worker.mjs', 'wrangler.jsonc',
    'build-rust-edge/portfolio-edge.js', 'build-rust-edge/portfolio-edge_bg.wasm',
  ]) {
    const bytes = readFileSync(path.startsWith('build-rust-edge/')
      ? join(output, path.slice('build-rust-edge/'.length))
      : join(app, path));
    if (!bytes.length || bytes.length > 25 * 1024 * 1024 || path.endsWith('.wasm') && !WebAssembly.validate(bytes)) {
      throw new Error('Invalid or oversize staged file: ' + path);
    }
    if (/\.(?:html|js|svg|css|wasm)$/.test(path)) checkStageContent(bytes.toString('utf8'), path);
    manifest[path] = { size: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') };
  }
  writeFileSync(join(assets, '.assetsignore'), '.trunk-lock\n.stage/\n');
  writeFileSync(join(output, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
  publish();
  console.log('Portfolio Cloudflare candidate: ' + Object.keys(manifest).length + ' verified files');
} finally {
  removeManagedDirectory(output);
}
