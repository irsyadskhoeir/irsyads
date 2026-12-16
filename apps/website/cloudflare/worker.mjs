import edge from '../build-rust-edge/website-edge_bg.wasm';
import { AssetDecision, initSync, plan_website_request } from '../build-rust-edge/website-edge.js';

initSync({ module: edge });

function reply(request, response, status = response.status, allowIndexing = false) {
  const headers = new Headers(response.headers);
  headers.set('Cache-Control', 'private, no-store');
  if (!allowIndexing) headers.set('X-Robots-Tag', 'noindex, nofollow');
  headers.set('X-Content-Type-Options', 'nosniff');
  headers.set('Referrer-Policy', 'no-referrer');
  headers.set('Content-Security-Policy', "base-uri 'self'; object-src 'none'; frame-ancestors 'none'");
  return new Response(request.method === 'HEAD' ? null : response.body, { status, headers });
}

function plain(status, message, extraHeaders) {
  const headers = new Headers(extraHeaders);
  headers.set('Content-Type', 'text/plain; charset=utf-8');
  return new Response(message + '\n', { status, headers });
}

export default {
  async fetch(request, { ASSETS, IRSYADS_PUBLIC_INDEXING }) {
    if (request.method !== 'GET' && request.method !== 'HEAD') {
      return reply(request, plain(405, 'Method Not Allowed', { Allow: 'GET, HEAD' }));
    }
    const url = new URL(request.url);
    const target = plan_website_request(url.pathname);
    switch (target) {
      case AssetDecision.Page:
      case AssetDecision.MissingPage: {
        const document = await ASSETS.fetch(new Request(new URL('/index.html', url), { method: request.method }));
        if (!document.ok) {
          return reply(request, plain(503, 'Service Unavailable'));
        }
        const allowIndexing = target === AssetDecision.Page && IRSYADS_PUBLIC_INDEXING === 'enabled' &&
          url.origin === 'https://irsyads.com';
        return reply(request, document, target === AssetDecision.Page ? 200 : 404, allowIndexing);
      }
      case AssetDecision.Asset: {
        const asset = await ASSETS.fetch(request);
        return reply(request, asset.status === 404 ? plain(404, 'Not Found') : asset);
      }
      default:
        return reply(request, plain(404, 'Not Found'));
    }
  },
};
