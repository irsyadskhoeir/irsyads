import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { parseHTML } from 'linkedom';
import { initSync, website_document_paths } from '../build-rust-edge/website-edge.js';

const require = createRequire(import.meta.url);
const { Miniflare, convertV4MiniflareOptions } = createRequire(require.resolve('wrangler'))('miniflare');
const app = new URL('../', import.meta.url);
const fullPath = path => fileURLToPath(new URL(path, app));
const read = path => readFile(fullPath(path));
const config = JSON.parse(await read('wrangler.jsonc'));
const manifest = JSON.parse(await read('build-rust-edge/manifest.json'));
const origin = 'https://irsyadskhoeir-institutional-website-staging.example.test';
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');

test('the offline Cloudflare package serves the canonical Rust website', async () => {
  assert.equal(config.name, 'irsyadskhoeir-institutional-website-staging');
  assert.equal(config.workers_dev, false);
  assert.equal(config.preview_urls, false);
  assert.ok(!config.route && !config.routes);
  assert.equal(config.assets.run_worker_first, true);
  assert.equal(config.assets.html_handling, 'none');
  assert.equal(config.assets.not_found_handling, 'none');

  for (const [path, entry] of Object.entries(manifest)) {
    const bytes = await read(path);
    assert.equal(bytes.length, entry.size, path);
    assert.equal(sha256(bytes), entry.sha256, path);
    assert.ok(entry.size <= 25 * 1024 * 1024, path);
  }
  initSync({ module: await read('build-rust-edge/website-edge_bg.wasm') });
  const paths = website_document_paths().split('\n');
  assert.equal(paths.length, 44);
  assert.equal(new Set(paths).size, 44);
  for (const path of ['/ar/contact', '/zh/contact', '/ar/privacy', '/zh/privacy', '/ar/privasi', '/zh/privasi']) {
    assert.ok(paths.includes(path), path);
  }

  const outbound = [];
  const options = {
    host: '127.0.0.1',
    modulesRoot: fullPath('.'),
    modules: [
      { type: 'ESModule', path: fullPath(config.main) },
      { type: 'ESModule', path: fullPath('build-rust-edge/website-edge.js') },
      { type: 'CompiledWasm', path: fullPath('build-rust-edge/website-edge_bg.wasm') },
    ],
    compatibilityDate: config.compatibility_date,
    assets: {
      directory: fullPath(config.assets.directory),
      binding: config.assets.binding,
      run_worker_first: config.assets.run_worker_first,
      routerConfig: { has_user_worker: true },
      assetConfig: { html_handling: config.assets.html_handling, not_found_handling: config.assets.not_found_handling },
    },
    outboundService: request => {
      outbound.push(request.url);
      return new Response(null, { status: 503 });
    },
  };
  const worker = new Miniflare(convertV4MiniflareOptions(options));
  const fetchLocal = (path, options = {}) => worker.dispatchFetch(origin + path, { redirect: 'manual', ...options });
  try {
    const shell = await read('dist/index.html');
    const shellDocument = parseHTML(shell.toString()).document;
    const aliases = { layanan: 'services', ecosystem: 'services', insights: 'news', privasi: 'privacy', syarat: 'terms' };
    const checkDocument = async (path, status) => {
      for (const method of ['GET', 'HEAD']) {
        const response = await fetchLocal(path, { method, headers: { 'If-None-Match': '*' } });
        assert.equal(response.status, status, method + ' ' + path);
        assert.equal(response.headers.get('location'), null, path);
        assert.match(response.headers.get('content-type'), /^text\/html/);
        assert.equal(response.headers.get('cache-control'), 'private, no-store', path);
        assert.equal(response.headers.get('x-robots-tag'), 'noindex, nofollow', path);
        assert.equal(response.headers.get('x-content-type-options'), 'nosniff', path);
        const bytes = Buffer.from(await response.arrayBuffer());
        if (method === 'HEAD' || status !== 200) {
          assert.deepEqual(bytes, method === 'GET' ? shell : Buffer.alloc(0));
          continue;
        }
        const pathname = new URL(origin + path).pathname.replace(/\/$/, '') || '/';
        const locale = /^(?:\/(id|ar|zh))(?:\/|$)/.exec(pathname)?.[1] ?? 'en-GB';
        const canonical = pathname.replace(/[^/]+$/, name => aliases[name] ?? name);
        const { document } = parseHTML(bytes.toString());
        assert.equal(document.documentElement.getAttribute('lang'), locale, path);
        assert.equal(document.documentElement.getAttribute('dir'), locale === 'ar' ? 'rtl' : 'ltr', path);
        assert.equal(document.querySelectorAll('head link[rel="canonical"]').length, 1, path);
        assert.equal(document.querySelector('head link[rel="canonical"]').getAttribute('href'), 'https://irsyads.com' + canonical, path);
        assert.match(document.title, /\S+.*IRSYADS/u, path);
        assert.ok(document.querySelector('meta[name="description"]').getAttribute('content').trim(), path);
        assert.equal(document.body.innerHTML, shellDocument.body.innerHTML, path);
        assert.equal(response.headers.get('etag'), null, path);
      }
    };
    for (const path of paths) {
      await checkDocument(path + '?source=q%2B1&next=%2Far%2Fprivasi', 200);
      if (path !== '/') await checkDocument(path + '/?source=q%2B1', 200);
    }
    const localized = parseHTML(await (await fetchLocal('/id/about')).text()).document;
    assert.match(localized.title, /Tentang/u);
    for (const path of ['/404', '/ar/about', '/zh/about', '/ar/missing', '/id/tidak-ada', '/cv', '/library', '/ar//privasi', '/id/privacy+']) {
      await checkDocument(path, 404);
    }
    for (const path of ['/404.html', '/index.html', '/missing.js', '/mascots/missing.webp', '/.trunk-lock', '/src/domain/mod.rs', '/wrangler.jsonc', '/ar%2Fprivacy']) {
      const response = await fetchLocal(path);
      assert.equal(response.status, 404, path);
      assert.match(response.headers.get('content-type'), /^text\/plain/);
      assert.equal(await response.text(), 'Not Found\n');
      const head = await fetchLocal(path, { method: 'HEAD' });
      assert.equal(head.status, 404, path);
      assert.equal(await head.text(), '');
    }
    for (const [path, entry] of Object.entries(manifest).filter(([path]) => path.startsWith('dist/') && path !== 'dist/index.html')) {
      const uri = '/' + path.slice('dist/'.length);
      const response = await fetchLocal(uri + '?revision=check');
      assert.equal(response.status, 200, uri);
      assert.equal(response.headers.get('cache-control'), 'private, no-store');
      assert.equal(sha256(Buffer.from(await response.arrayBuffer())), entry.sha256);
      if (uri.endsWith('.wasm')) assert.equal(response.headers.get('content-type'), 'application/wasm');
      const head = await fetchLocal(uri, { method: 'HEAD' });
      assert.equal(head.status, 200, uri);
      assert.equal(await head.text(), '');
    }
    const post = await fetchLocal('/ar/contact', { method: 'POST', body: 'example' });
    assert.equal(post.status, 405);
    assert.equal(post.headers.get('allow'), 'GET, HEAD');

    const stagedOnPublicHost = await worker.dispatchFetch('https://irsyads.com/id/about', { method: 'HEAD' });
    assert.equal(stagedOnPublicHost.headers.get('x-robots-tag'), 'noindex, nofollow');
    const publicOrigin = 'https://irsyads.com';
    const sitemapPaths = ['/sitemap.xml', '/sitemap-index.xml', '/sitemap-0.xml'];
    const checkSitemapClosed = async host => {
      const spoofedHeaders = { 'X-Forwarded-Host': 'irsyads.com', 'X-Forwarded-Proto': 'https' };
      const robots = await worker.dispatchFetch(host + '/robots.txt', { headers: spoofedHeaders });
      assert.equal(robots.headers.get('x-robots-tag'), 'noindex, nofollow');
      assert.equal(await robots.text(), 'User-agent: *\nDisallow: /\n');
      for (const path of sitemapPaths) {
        const response = await worker.dispatchFetch(host + path, { headers: spoofedHeaders });
        assert.equal(response.status, 404, host + path);
        assert.equal(response.headers.get('cache-control'), 'private, no-store');
        assert.equal(response.headers.get('x-robots-tag'), 'noindex, nofollow');
        await response.body?.cancel();
      }
    };
    await checkSitemapClosed(publicOrigin);
    await worker.setOptions(convertV4MiniflareOptions({ ...options, bindings: { IRSYADS_PUBLIC_INDEXING: 'enabled' } }));
    for (const host of [origin, 'https://www.irsyads.com', 'http://irsyads.com', 'https://irsyads.com:8443']) {
      await checkSitemapClosed(host);
    }
    const publicRobots = await worker.dispatchFetch(publicOrigin + '/robots.txt');
    assert.equal(publicRobots.status, 200);
    assert.equal(publicRobots.headers.get('content-type'), 'text/plain; charset=utf-8');
    assert.equal(await publicRobots.text(), 'User-agent: *\nAllow: /\nSitemap: https://irsyads.com/sitemap-index.xml\n');
    const headRobots = await worker.dispatchFetch(publicOrigin + '/robots.txt', { method: 'HEAD' });
    assert.equal(headRobots.status, 200);
    assert.equal(await headRobots.text(), '');
    const readSitemap = async path => {
      const response = await worker.dispatchFetch(publicOrigin + path + '?source=example');
      assert.equal(response.status, 200, path);
      assert.equal(response.headers.get('content-type'), 'application/xml; charset=utf-8');
      assert.equal(response.headers.get('x-robots-tag'), null);
      assert.equal(response.headers.get('cache-control'), 'private, no-store');
      const head = await worker.dispatchFetch(publicOrigin + path, { method: 'HEAD' });
      assert.equal(head.status, 200);
      assert.equal(head.headers.get('content-type'), 'application/xml; charset=utf-8');
      assert.equal(await head.text(), '');
      const post = await worker.dispatchFetch(publicOrigin + path, { method: 'POST' });
      assert.equal(post.status, 405);
      assert.equal(post.headers.get('allow'), 'GET, HEAD');
      await post.body?.cancel();
      return response.text();
    };
    const index = await readSitemap('/sitemap-index.xml');
    assert.match(index, /<sitemapindex xmlns="http:\/\/www.sitemaps.org\/schemas\/sitemap\/0\.9">/);
    assert.deepEqual([...index.matchAll(/<loc>([^<]+)<\/loc>/g)].map(match => match[1]), [publicOrigin + '/sitemap-0.xml']);
    const sitemap = await readSitemap('/sitemap.xml');
    assert.match(sitemap, /<urlset xmlns="http:\/\/www.sitemaps.org\/schemas\/sitemap\/0\.9">/);
    assert.equal(await readSitemap('/sitemap-0.xml'), sitemap);
    const locations = [...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map(match => match[1]);
    const canonicals = [...new Set(paths.map(path => publicOrigin + path.replace(/[^/]+$/, name => aliases[name] ?? name)))];
    assert.deepEqual(locations.sort(), canonicals.sort());
    for (const location of locations) {
      const response = await worker.dispatchFetch(location);
      assert.equal(response.status, 200, location);
      assert.equal(response.headers.get('x-robots-tag'), null, location);
      const { document } = parseHTML(await response.text());
      assert.equal(document.querySelector('head link[rel="canonical"]').getAttribute('href'), location);
    }
    for (const [url, status, robots] of [
      ['https://irsyads.com/id/about', 200, null],
      ['https://irsyads.com/', 200, null],
      ['https://irsyads.com/id/missing', 404, 'noindex, nofollow'],
      ['https://irsyads.com/missing.js', 404, 'noindex, nofollow'],
      ['https://irsyads.com:8443/id/about', 200, 'noindex, nofollow'],
      ['http://irsyads.com/id/about', 200, 'noindex, nofollow'],
      ['https://irsyadskhoeir-institutional-website-staging.example.workers.dev/id/about', 200, 'noindex, nofollow'],
    ]) {
      for (const method of ['GET', 'HEAD']) {
        const response = await worker.dispatchFetch(url, { method });
        assert.equal(response.status, status, url);
        assert.equal(response.headers.get('x-robots-tag'), robots, url);
        assert.equal(response.headers.get('cache-control'), 'private, no-store', url);
        await response.body?.cancel();
      }
    }
    assert.deepEqual(outbound, []);
  } finally {
    await worker.dispose();
  }
});
