import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { parseHTML } from 'linkedom';
import { checkStageContent, languagePrefix, languages, publicHref } from './content.mjs';
import { initSync, portfolio_document_paths } from '../build-rust-edge/portfolio-edge.js';

const require = createRequire(import.meta.url);
const { Miniflare, convertV4MiniflareOptions } = createRequire(require.resolve('wrangler'))('miniflare');
const app = new URL('../', import.meta.url);
const pathFor = path => fileURLToPath(new URL(path, app));
const read = path => readFile(pathFor(path));
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const config = JSON.parse(await read('wrangler.jsonc'));
const manifest = JSON.parse(await read('build-rust-edge/manifest.json'));
initSync({ module: await read('build-rust-edge/portfolio-edge_bg.wasm') });

test('staging sign-in returns readers to the portfolio route in each language', () => {
  for (const path of portfolio_document_paths().split('\n')) {
    const suffix = path + '?focus=research%20notes&tag=1&tag=2#publications';
    const login = new URL('http://localhost:4323/?intent=login&lang=id');
    login.searchParams.set('redirect', 'https://irsyads.com' + suffix);
    const rewritten = new URL(publicHref(login.href));
    assert.equal(rewritten.origin, 'https://id.irsyads.com');
    assert.equal(rewritten.searchParams.get('redirect'), 'https://portfolio.irsyads.com' + suffix);
    assert.equal(rewritten.searchParams.get('intent'), 'login');
    assert.equal(rewritten.searchParams.get('lang'), 'id');
    assert.equal(publicHref(rewritten.href), rewritten.href);

    login.protocol = 'https:';
    login.host = 'id.irsyads.com';
    login.port = '';
    assert.equal(publicHref(login.href), rewritten.href);
  }
  for (const target of ['https://irsyads.com/id/contact', 'https://academy.irsyads.com/', 'https://example.test/id/cv']) {
    const login = new URL('https://id.irsyads.com/');
    login.searchParams.set('redirect', target);
    assert.equal(publicHref(login.href), login.href);
  }
});

test('the portfolio staging package preserves approved content and isolates Verify Offline', async () => {
  assert.equal(config.name, 'irsyadskhoeir-professional-portfolio-staging');
  assert.equal(config.workers_dev, false);
  assert.equal(config.preview_urls, false);
  assert.equal(Boolean(config.route || config.routes), false);
  assert.equal(config.assets.run_worker_first, true);
  for (const [path, info] of Object.entries(manifest)) {
    const bytes = await read(path);
    assert.equal(bytes.length, info.size, path);
    assert.equal(digest(bytes), info.sha256, path);
    assert.ok(info.size <= 25 * 1024 * 1024, path);
    assert.doesNotMatch(path, /\.(?:pdf|sqlite)$|\/sertifikat\/|verify.offline/i);
    if (/\.(?:html|js|svg|css|wasm)$/.test(path)) checkStageContent(bytes.toString('utf8'), path);
  }
  assert.deepEqual(await read('build-rust-edge/assets/irsyad.webp'), await read('public/irsyad.webp'));
  const documents = portfolio_document_paths().split('\n');
  assert.equal(documents.length, 28);
  assert.equal(new Set(documents).size, 28);
  const dependencies = [];
  const options = {
    host: '127.0.0.1',
    modulesRoot: pathFor('.'),
    modules: [
      { type: 'ESModule', path: pathFor(config.main) },
      { type: 'ESModule', path: pathFor('build-rust-edge/portfolio-edge.js') },
      { type: 'CompiledWasm', path: pathFor('build-rust-edge/portfolio-edge_bg.wasm') },
    ],
    compatibilityDate: config.compatibility_date,
    assets: {
      directory: pathFor(config.assets.directory),
      binding: config.assets.binding,
      run_worker_first: config.assets.run_worker_first,
      routerConfig: { has_user_worker: true },
      assetConfig: { html_handling: config.assets.html_handling, not_found_handling: config.assets.not_found_handling },
    },
    outboundService: request => {
      dependencies.push(request.url);
      return new Response(null, { status: 503 });
    },
  };
  const worker = new Miniflare(convertV4MiniflareOptions(options));
  const fetch = (path, method = 'GET') => worker.dispatchFetch('https://portfolio.example.test' + path, { method, redirect: 'manual' });
  const status = async (path, expected, mime) => {
    for (const method of ['GET', 'HEAD']) {
      const response = await fetch(path, method);
      assert.equal(response.status, expected, method + ' ' + path);
      assert.equal(response.headers.get('Location'), null, path);
      assert.equal(response.headers.get('Cache-Control'), 'private, no-store', path);
      assert.equal(response.headers.get('X-Robots-Tag'), 'noindex, nofollow', path);
      assert.match(response.headers.get('content-type'), mime);
      if (method === 'HEAD') assert.equal(await response.text(), '');
      else await response.body?.cancel();
    }
  };
  try {
    for (const path of documents) {
      await status(path + '?source=check%2B1', 200, /^text\/html/);
      if (path !== '/') await status(path + '/', 200, /^text\/html/);
      const response = await fetch(path + '?source=canonical%2Bcheck');
      const { document } = parseHTML(await response.text());
      const locale = /^\/(id|ar|zh)(?:\/|$)/.exec(path)?.[1] ?? 'en';
      const canonical = path.replace(/\/about$/, '') || '/';
      assert.equal(document.documentElement.getAttribute('lang'), locale, path);
      assert.equal(document.documentElement.getAttribute('dir'), locale === 'ar' ? 'rtl' : 'ltr', path);
      assert.equal(document.querySelectorAll('head link[rel="canonical"]').length, 1, path);
      assert.equal(document.querySelector('head link[rel="canonical"]').getAttribute('href'), 'https://portfolio.irsyads.com' + canonical, path);
      assert.match(document.title, /Muhammad Irsyad Sirojul Khoeir/u, path);
      assert.notEqual(document.title, 'Muhammad Irsyad Sirojul Khoeir — Portfolio', path);
      assert.ok(document.querySelector('meta[name="description"]').getAttribute('content').trim(), path);
      assert.equal(response.headers.get('etag'), null, path);
    }
    for (const lang of languages) {
      const prefix = languagePrefix(lang);
      for (const edition of ['minimalis', 'dengan-qr', 'tanpa-qr']) {
        const url = prefix + '/cv/cetak/' + edition + '/?print=1';
        await status(url, 200, /^text\/html/);
        const response = await fetch(url);
        const html = await response.text();
        assert.match(html, /data-irsyads-print/);
        assert.match(html, /Muhammad Irsyad Sirojul Khoeir/);
        assert.match(html, /<script type="module">/);
        assert.equal(html.includes('class="profil-qr"'), edition !== 'tanpa-qr');
        assert.equal(response.headers.get('Content-Security-Policy').includes("frame-ancestors 'self'"), true);
      }
    }
    for (const path of ['/404', '/verify/offline', '/verify/offline/MIN-ID-20261210', '/ar/cv/cetak/other', '/unregistered']) {
      await status(path, 404, /^text\/html/);
    }
    for (const path of ['/index.html', '/print/id-tanpa-qr.html', '/cv/Muhammad-Irsyad-Sirojul-Khoeir-CV.pdf', '/sertifikat/01-cps-action-training-2024.webp', '/.trunk-lock']) {
      await status(path, 404, /^text\/plain/);
    }
    const photo = await fetch('/irsyad.webp');
    assert.equal(photo.status, 200);
    assert.equal(digest(Buffer.from(await photo.arrayBuffer())), manifest['build-rust-edge/assets/irsyad.webp'].sha256);
    assert.equal((await fetch('/ar/cv', 'POST')).status, 405);

    const stagedOnPublicHost = await worker.dispatchFetch('https://portfolio.irsyads.com/ar/cv', { method: 'HEAD' });
    assert.equal(stagedOnPublicHost.headers.get('x-robots-tag'), 'noindex, nofollow');
    const canonical = 'https://portfolio.irsyads.com';
    const checkSitemapClosed = async host => {
      const headers = { 'X-Forwarded-Host': 'portfolio.irsyads.com', 'X-Forwarded-Proto': 'https' };
      const robots = await worker.dispatchFetch(host + '/robots.txt', { headers });
      assert.equal(robots.headers.get('x-robots-tag'), 'noindex, nofollow');
      assert.equal(await robots.text(), 'User-agent: *\nDisallow: /\n');
      const sitemap = await worker.dispatchFetch(host + '/sitemap.xml', { headers });
      assert.equal(sitemap.status, 404, host);
      assert.equal(sitemap.headers.get('cache-control'), 'private, no-store');
      assert.equal(sitemap.headers.get('x-robots-tag'), 'noindex, nofollow');
      await sitemap.body?.cancel();
    };
    await checkSitemapClosed(canonical);
    await worker.setOptions(convertV4MiniflareOptions({ ...options, bindings: { IRSYADS_PUBLIC_INDEXING: 'enabled' } }));
    for (const host of ['https://portfolio.example.test', 'https://irsyads.com', 'http://portfolio.irsyads.com', 'https://portfolio.irsyads.com:8443']) {
      await checkSitemapClosed(host);
    }
    const robots = await worker.dispatchFetch(canonical + '/robots.txt');
    assert.equal(robots.status, 200);
    assert.equal(robots.headers.get('content-type'), 'text/plain; charset=utf-8');
    assert.equal(await robots.text(), `User-agent: *\nAllow: /\nSitemap: ${canonical}/sitemap.xml\n`);
    const robotsHead = await worker.dispatchFetch(canonical + '/robots.txt', { method: 'HEAD' });
    assert.equal(robotsHead.status, 200);
    assert.equal(await robotsHead.text(), '');
    const sitemap = await worker.dispatchFetch(canonical + '/sitemap.xml?source=example');
    assert.equal(sitemap.status, 200);
    assert.equal(sitemap.headers.get('content-type'), 'application/xml; charset=utf-8');
    assert.equal(sitemap.headers.get('cache-control'), 'private, no-store');
    assert.equal(sitemap.headers.get('x-robots-tag'), null);
    const xml = await sitemap.text();
    assert.match(xml, /<urlset xmlns="http:\/\/www.sitemaps.org\/schemas\/sitemap\/0\.9">/);
    const locations = [...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map(match => match[1]);
    assert.deepEqual(locations, ['/', '/id', '/ar', '/zh', '/cv', '/id/cv', '/ar/cv', '/zh/cv'].map(path => canonical + path));
    for (const location of locations) {
      const response = await worker.dispatchFetch(location);
      assert.equal(response.status, 200, location);
      assert.equal(response.headers.get('x-robots-tag'), null, location);
      const { document } = parseHTML(await response.text());
      assert.equal(document.querySelector('head link[rel="canonical"]').getAttribute('href'), location);
    }
    const sitemapHead = await worker.dispatchFetch(canonical + '/sitemap.xml', { method: 'HEAD' });
    assert.equal(sitemapHead.status, 200);
    assert.equal(await sitemapHead.text(), '');
    const sitemapPost = await worker.dispatchFetch(canonical + '/sitemap.xml', { method: 'POST' });
    assert.equal(sitemapPost.status, 405);
    assert.equal(sitemapPost.headers.get('allow'), 'GET, HEAD');
    await sitemapPost.body?.cancel();
    const publicChecks = [
      ...documents.map(path => [canonical + path, 200, /\/cv\//.test(path) ? 'noindex, nofollow' : null]),
      [canonical + '/zh/cv/cetak/dengan-qr/', 200, 'noindex, nofollow'],
      [canonical + '/id/cv/resume/?source=example', 200, 'noindex, nofollow'],
      [canonical + '/missing', 404, 'noindex, nofollow'],
      [canonical + '/verify/offline', 404, 'noindex, nofollow'],
      [canonical + '/missing.js', 404, 'noindex, nofollow'],
      ['http://portfolio.irsyads.com/cv', 200, 'noindex, nofollow'],
      ['https://portfolio.irsyads.com:8443/cv', 200, 'noindex, nofollow'],
      ['https://irsyadskhoeir-professional-portfolio-staging.example.workers.dev/cv', 200, 'noindex, nofollow'],
    ];
    for (const [url, expectedStatus, robots] of publicChecks) {
      for (const method of ['GET', 'HEAD']) {
        const response = await worker.dispatchFetch(url, { method });
        assert.equal(response.status, expectedStatus, url);
        assert.equal(response.headers.get('x-robots-tag'), robots, url);
        assert.equal(response.headers.get('cache-control'), 'private, no-store', url);
        await response.body?.cancel();
      }
    }
    assert.deepEqual(dependencies, []);
  } finally {
    await worker.dispose();
  }
});
