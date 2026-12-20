import { defineMiddleware } from 'astro:middleware';
import { env } from 'cloudflare:workers';

export const onRequest = defineMiddleware(async ({ request, url }, next) => {
  const response = await next();
  const headers = new Headers(response.headers);
  const privatePath = /^\/(?:masuk|keranjang|checkout|akun|jual|admin|cari)(?:\/|$)/.test(url.pathname);
  const isApi = url.pathname.startsWith('/api/');
  if (privatePath || request.headers.has('Cookie') || request.headers.has('Authorization') || headers.has('Set-Cookie')) {
    headers.set('Cache-Control','private, no-store');
  } else if (String(env.ENVIRONMENT) === 'production' && !url.search && response.status === 200
    && /^\/(?:produk(?:\/[^/]+)?|toko(?:\/[^/]+)?|kategori\/[^/]+)?$/.test(url.pathname)) {
    headers.set('Cache-Control','public, max-age=30, s-maxage=30');
  }
  if (String(env.ENVIRONMENT) !== 'production' || privatePath) headers.set('X-Robots-Tag','noindex, nofollow');
  headers.set('X-Content-Type-Options','nosniff');
  headers.set('X-Frame-Options','DENY');
  headers.set('Permissions-Policy','camera=(), microphone=(), geolocation=()');
  headers.set('Referrer-Policy','strict-origin-when-cross-origin');
  if (url.protocol === 'https:' && String(env.ENVIRONMENT) === 'production') headers.set('Strict-Transport-Security','max-age=31536000');
  if (!isApi) {
    const providerFrame = env.FIREBASE_AUTH_DOMAIN && /^[a-z0-9.-]+$/i.test(env.FIREBASE_AUTH_DOMAIN)
      ? ' https://' + env.FIREBASE_AUTH_DOMAIN : '';
    headers.set('Content-Security-Policy', "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; form-action 'self'; img-src 'self' https: data: blob:; font-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline' https://apis.google.com; connect-src 'self' https://identitytoolkit.googleapis.com https://securetoken.googleapis.com https://www.googleapis.com; frame-src 'self' https://accounts.google.com https://www.openstreetmap.org" + providerFrame);
  }
  return new Response(response.body,{status:response.status,statusText:response.statusText,headers});
});
