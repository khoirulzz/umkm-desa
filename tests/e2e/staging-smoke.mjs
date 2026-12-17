import assert from 'node:assert/strict';
import { pathToFileURL } from 'node:url';

export async function stagingSmoke(env = process.env, fetcher = fetch) {
  const configured = env.PASAR_STAGING_ORIGIN ?? '';
  assert.match(configured, /^https:\/\/pasar-web-staging\.[a-z0-9-]+\.workers\.dev$/i,
    'Gunakan origin HTTPS Workers staging yang ditetapkan; origin lain ditolak.');
  const origin = new URL(configured).origin;
  const project = env.PASAR_STAGING_FIREBASE_PROJECT;
  const client = env.CF_ACCESS_CLIENT_ID;
  const secret = env.CF_ACCESS_CLIENT_SECRET;
  assert.ok(project && /(?:^|-)staging(?:-|$)/.test(project), 'Project Firebase staging terpisah wajib ditetapkan.');
  assert.ok(client && secret, 'Sediakan service token Access melalui variabel lingkungan.');

  const get = (path, authenticated = true) => fetcher(new URL(path, origin), {
    redirect: 'manual',
    signal: AbortSignal.timeout(15_000),
    headers: authenticated ? { 'CF-Access-Client-Id': client, 'CF-Access-Client-Secret': secret } : {},
  });
  const isDeniedByAccess = (response) => {
    if ([401, 403].includes(response.status)) return true;
    const next = response.headers.get('location');
    if (![302, 303, 307, 308].includes(response.status) || !next) return false;
    const login = new URL(next, origin);
    return login.protocol === 'https:' && login.hostname.endsWith('.cloudflareaccess.com')
      && login.pathname.startsWith('/cdn-cgi/access/login');
  };
  for (const path of ['/', '/api/v1/config']) {
    const out = await get(path, false);
    assert.ok(isDeniedByAccess(out), `Access tidak memblokir GET ${path}: HTTP ${out.status}.`);
  }

  const checked = async (path, status = 200) => {
    const out = await get(path);
    assert.equal(out.status, status, `HTTP tidak sesuai: GET ${path}.`);
    assert.match(out.headers.get('x-robots-tag') ?? '', /\bnoindex\b/i, `Noindex tidak ada: ${path}.`);
    return out;
  };
  const config = await checked('/api/v1/config');
  const data = (await config.json()).data;
  assert.ok(data?.identity?.apiKey && data.identity.authDomain, 'Konfigurasi login Firebase belum lengkap.');
  assert.ok(data.identity.projectId === project, 'Firebase bukan project staging yang ditetapkan.');
  assert.ok(!data.sid_url, 'Tautan SID harus tetap kosong selama pembekuan integrasi.');

  const search = await checked('/cari?q=keripik');
  assert.match(await search.text(), /href=["']\/produk\/keripik-singkong["']/, 'Fixture tidak ditemukan pada HTML hasil pencarian.');
  const product = await checked('/produk/keripik-singkong');
  assert.match(await product.text(), /Keripik Singkong/);
  await checked('/produk/fixture-tidak-ada', 404);

  const privatePage = await checked('/akun/pesanan', 302);
  const next = new URL(privatePage.headers.get('location') ?? '/', origin);
  assert.ok(next.origin === origin && next.pathname === '/masuk', 'Akun marketplace harus tetap meminta login.');
  assert.match(privatePage.headers.get('cache-control') ?? '', /\bno-store\b/i);

  return ['Access web dan API', 'konfigurasi Firebase staging', 'SSR katalog dan 404', 'login gate marketplace'];
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    for (const check of await stagingSmoke()) console.log('Lulus: ' + check);
  } catch (error) {
    console.error('Smoke staging gagal: ' + error.message);
    process.exitCode = 1;
  }
}
