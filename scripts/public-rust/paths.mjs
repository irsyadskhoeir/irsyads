export const locales = ['en', 'id', 'ar', 'zh'];
export const cvFormats = ['academic', 'resume', 'formal', 'profesional', 'minimalis'];
export const printFormats = ['tanpa-qr', 'dengan-qr'];

const applications = ['website', 'portfolio'];
const appConfig = [
  '.cargo/config.toml', 'Cargo.toml', 'Trunk.toml', 'index.html', 'wrangler.jsonc',
  'cloudflare/package.mjs', 'cloudflare/worker.mjs', 'cloudflare/worker.test.mjs',
];
const assets = [
  ...['jakarta.ttf', 'jakarta-semibold.ttf', 'lpmq-isep-misbah.woff2', 'lpmq-msi-isyarat.woff2',
    'playfair.ttf', 'Jakarta-OFL.txt', 'Playfair-OFL.txt'].map(file => 'design/assets/assets/font/' + file),
  'design/assets/assets/img/latar/umum.webp',
  ...['academy', 'curriculum', 'letters', 'ruang', 'verify'].map(file => 'design/assets/assets/img/cuplikan/' + file + '.webp'),
  ...['owl', 'cat', 'fox-ink'].flatMap(animal => ['directions', 'reactions'].map(frame =>
    'design/assets/mascots/page-mascot/' + animal + '-' + frame + '.webp')),
  'design/assets/mascots/page-mascot/LICENSE.txt',
  'design/assets/mascots/irsyads-wizard-owl.webp',
  'design/tokens/irsyads.css',
];
const publicPortfolio = [
  'about/design.css', 'home/controls.css', 'favicon.svg', 'irsyad.webp', 'irsyads-mark.svg', 'irsyads-pen.svg',
  'fonts/inter.LICENSE', 'fonts/inter.woff2', 'fonts/newsreader.LICENSE', 'fonts/newsreader.woff2',
  ...locales.flatMap(locale => cvFormats.map(format => 'cv-style/' + locale + '-' + format + '.css')),
];

export const copiedFiles = [
  'crates/core/Cargo.toml', 'crates/core/src/lib.rs',
  'crates/ui/Cargo.toml', 'crates/ui/src/brand.rs', 'crates/ui/src/lib.rs', 'crates/ui/src/tokens.rs',
  ...applications.flatMap(app => appConfig.map(file => 'apps/' + app + '/' + file)),
  ...['interface.css', 'src/bin/edge-website.rs', 'src/bin/preview.rs', 'src/domain/localized.rs',
    'src/domain/mod.rs', 'src/http.rs', 'src/lib.rs', 'src/main.rs', 'src/presentation/contact_copy.rs',
    'src/presentation/mod.rs', 'src/routes/mod.rs'].map(file => 'apps/website/' + file),
  ...['build.rs', 'cloudflare/content.mjs', 'src/about/browser.rs', 'src/about/browser/reel.rs',
    'src/about/copy.rs', 'src/about/mod.rs', 'src/bin/edge-portfolio.rs', 'src/cv/browser.rs',
    'src/cv/documents.rs', 'src/cv/mod.rs', 'src/lib.rs', 'src/main.rs', 'src/mascot.rs',
    'src/portfolio.rs', 'src/routes.rs'].map(file => 'apps/portfolio/' + file),
  ...publicPortfolio.map(file => 'apps/portfolio/public/' + file),
  ...assets,
  'scripts/public-rust/paths.mjs', 'scripts/public-rust/verify-source.mjs', 'scripts/public-rust/release.mjs',
];

export const printPath = (language, edition) =>
  'apps/portfolio/public/' + (language === 'en' ? '' : language + '/') + 'cv/cetak/' + edition + '/index.html';

export const contentFiles = locales.flatMap(locale => [
  'apps/portfolio/src/about/' + locale + '.html',
  ...cvFormats.map(format => 'apps/portfolio/src/cv/' + locale + '-' + format + '.html'),
  ...printFormats.map(format => printPath(locale, format)),
]);

export const sourceManifest = 'source-manifest.sha256';
export const sourceFiles = [
  ...copiedFiles, ...contentFiles,
  '.gitattributes', '.gitignore', '.github/workflows/rust-ci.yml',
  'Cargo.lock', 'Cargo.toml', 'package.json', 'package-lock.json', 'README.md', 'SECURITY.md',
  'rust-toolchain.toml', sourceManifest,
].sort();
