import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { parseHTML } from 'linkedom';

const app = new URL('../', import.meta.url);
export const languages = ['en', 'id', 'ar', 'zh'];
const formats = ['academic', 'resume', 'formal', 'profesional', 'minimalis'];
const qrLabel = ['Print with ORCID QR', 'Cetak dengan QR ORCID', 'طباعة مع رمز ORCID', '打印含 ORCID 二维码的简历'];
const printNote = [
  'Print the latest CV or save it as a PDF. The QR edition links to the ORCID profile.',
  'Cetak CV terbaru atau simpan sebagai PDF. QR pada edisi tersebut membuka profil ORCID.',
  'اطبع أحدث سيرة ذاتية أو احفظها بصيغة PDF. يفتح رمز QR الملف الشخصي على ORCID.',
  '打印最新简历或保存为 PDF。带二维码的版本链接到 ORCID 个人资料。',
];
const website = 'https://irsyads.com';
const portfolio = 'https://portfolio.irsyads.com';
const identity = 'https://id.irsyads.com';
const localIdentity = 'http://localhost:4323';
const portfolioPaths = new Set(languages.flatMap(lang => {
  const prefix = languagePrefix(lang);
  return [prefix || '/', prefix + '/about', prefix + '/cv',
    ...formats.filter(format => format !== 'academic').map(format => prefix + '/cv/' + format)];
}));
const prohibited = /https?:\/\/(?:localhost|127(?:\.\d{1,3}){3}|0\.0\.0\.0|10(?:\.\d{1,3}){3}|192\.168(?:\.\d{1,3}){2}|172\.(?:1[6-9]|2\d|3[01])(?:\.\d{1,3}){2})(?=[:/\s"'\x00]|$)|\/verify\/offline|Verify-Offline-|Verify-LAN-|MIN-(?:EN|ID|AR|ZH)-20261210|["']\/sertifikat\//i;

export function checkStageContent(content, filename) {
  if (prohibited.test(content)) throw new Error('Local verification or private asset reference in ' + filename);
}

export function publicHref(value) {
  if (value === 'https://github.com/irsyadmsk') return 'https://github.com/irsyadskhoeir';
  if (!value.startsWith('http://localhost:432') && !value.startsWith(identity + '/')) return value;
  const local = new URL(value);
  if (local.origin === identity || local.origin === localIdentity) {
    const destination = new URL(local.href);
    destination.protocol = 'https:';
    destination.host = 'id.irsyads.com';
    destination.port = '';
    const target = URL.parse(destination.searchParams.get('redirect') ?? '');
    const path = target?.pathname.replace(/\/$/, '') || '/';
    if (target?.origin === website && !target.username && !target.password && portfolioPaths.has(path)) {
      destination.searchParams.set('redirect', portfolio + target.pathname + target.search + target.hash);
    }
    return destination.href;
  }
  if (local.origin !== 'http://localhost:4324') return value;
  const section = local.pathname.replace(/^\/(?:id|ar|zh)(?=\/)/, '').split('/')[1];
  const services = {
    library: 'https://library.irsyads.com',
    quran: 'https://library.irsyads.com',
    hadis: 'https://library.irsyads.com',
    kelas: 'https://academy.irsyads.com',
    courses: 'https://academy.irsyads.com',
    apps: 'https://tools.irsyads.com',
  };
  if (section === 'kelas' || section === 'courses' || section === 'apps') {
    return services[section] + '/' + local.search + local.hash;
  }
  const path = local.pathname;
  const canonical = /^(?:\/ar|\/zh)\/(?:layanan|syarat)$/.test(path) ? path.slice(3) : path;
  return (services[section] ?? website) + canonical + local.search + local.hash;
}

function sanitize(document, lang, format = '') {
  for (const gallery of document.querySelectorAll('[data-sertifikat-galeri]')) gallery.remove();
  for (const attachment of document.querySelectorAll('img[src^="/sertifikat/"], [data-src^="/sertifikat/"]')) {
    attachment.remove();
  }
  for (const link of document.querySelectorAll('a[href]')) {
    const href = link.getAttribute('href');
    if (/^\/verify\/offline(?:\/|$)/.test(href)) {
      if (format === 'minimalis') {
        const index = languages.indexOf(lang);
        const actions = document.querySelector('.cvm-aksi');
        const intro = link.closest('.cvm-info p');
        if (!actions || !intro) throw new Error('Missing minimalist CV print controls for ' + lang);
        link.setAttribute('href', languagePrefix(lang) + '/cv/cetak/dengan-qr');
        link.setAttribute('class', 'press cvm-unduh');
        link.textContent = qrLabel[index];
        actions.append(link);
        intro.textContent = printNote[index];
      } else {
        link.remove();
      }
    } else if (/^\/cv\/[^?#]+\.pdf(?:[?#]|$)/i.test(href)) {
      link.remove();
    } else {
      link.setAttribute('href', publicHref(href));
    }
    if (/^\/(?:id\/|ar\/|zh\/)?cv\/cetak\//.test(link.getAttribute('href') ?? '')) {
      // These documents have their own HTML response outside the Leptos router.
      const relationship = new Set((link.getAttribute('rel') ?? '').split(/\s+/).filter(Boolean));
      relationship.add('external');
      link.setAttribute('rel', [...relationship].join(' '));
    }
  }
}

export function languagePrefix(lang) {
  return lang === 'en' ? '' : '/' + lang;
}

export async function buildFragments(output) {
  for (const directory of ['about', 'cv']) await mkdir(join(output, directory), { recursive: true });
  for (const lang of languages) {
    const files = ['about/' + lang + '.html', ...formats.map(format => 'cv/' + lang + '-' + format + '.html')];
    for (const file of files) {
      const html = await readFile(new URL('src/' + file, app), 'utf8');
      const { document } = parseHTML('<!doctype html><html><head></head><body>' + html + '</body></html>');
      sanitize(document, lang, file.endsWith('-minimalis.html') ? 'minimalis' : '');
      const content = document.body.innerHTML;
      checkStageContent(content, file);
      await writeFile(join(output, file), content);
    }
  }
}

async function printDocument(lang, version) {
  const name = 'public' + languagePrefix(lang) + '/cv/cetak/' + version + '/index.html';
  const { document } = parseHTML(await readFile(new URL(name, app), 'utf8'));
  const qr = document.querySelector('.profil-qr a');
  if (version === 'dengan-qr' && (!qr?.querySelector('svg') || !qr.href.startsWith('https://orcid.org/'))) {
    throw new Error('Expected the public ORCID QR in ' + name);
  }
  sanitize(document, lang);
  for (const script of document.querySelectorAll('script')) script.remove();
  checkStageContent(document.toString(), name);
  return document;
}

export async function buildPrintSource(lang, version) {
  return (await printDocument(lang, version)).toString();
}

export async function buildPrintDocument(lang, version, bootstrap) {
  const document = await printDocument(lang, version);
  document.body.setAttribute('data-irsyads-print', '');
  const transitions = document.createElement('style');
  transitions.textContent = `
@view-transition { navigation: auto; }
@media (prefers-reduced-motion: reduce) {
  ::view-transition-old(root), ::view-transition-new(root) { animation: none; }
}
`;
  document.head.append(transitions);
  const script = document.createElement('script');
  script.type = 'module';
  script.textContent = bootstrap;
  document.body.append(script);
  return document.toString();
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const output = process.argv[2];
  if (!output) throw new Error('The staged content directory is required');
  await buildFragments(output);
}
