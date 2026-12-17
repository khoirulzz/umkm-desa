import assert from 'node:assert/strict';
import { test } from 'node:test';
import { stagingSmoke } from './staging-smoke.mjs';

const env = {
  PASAR_STAGING_ORIGIN: 'https://pasar-web-staging.fixture.workers.dev',
  PASAR_STAGING_FIREBASE_PROJECT: 'pasar-fixture-staging',
  CF_ACCESS_CLIENT_ID: 'fixture-id', CF_ACCESS_CLIENT_SECRET: 'fixture-secret',
};
const guarded = (body, status = 200, headers = {}) => new Response(body, {
  status, headers: { 'X-Robots-Tag': 'noindex, nofollow', ...headers },
});
const routes = (problem) => async (url, options) => {
  assert.equal(url.origin, env.PASAR_STAGING_ORIGIN);
  assert.equal(options.redirect, 'manual');
  if (!options.headers['CF-Access-Client-Id']) {
    assert.equal(options.headers['CF-Access-Client-Secret'], undefined);
    if (problem === 'public' && url.pathname === '/api/v1/config') return guarded('open');
    return new Response(null, { status: 302, headers: {
      Location: 'https://fixture.cloudflareaccess.com/cdn-cgi/access/login/example',
    } });
  }
  assert.equal(options.headers['CF-Access-Client-Secret'], env.CF_ACCESS_CLIENT_SECRET);
  switch (url.pathname) {
    case '/api/v1/config':
      return guarded(JSON.stringify({ data: {
        identity: { apiKey: 'dummy', authDomain: 'fixture.firebaseapp.com',
          projectId: problem === 'identity' ? 'wrong-project' : env.PASAR_STAGING_FIREBASE_PROJECT },
        sid_url: problem === 'sid' ? 'https://example.invalid/' : null,
      } }), 200, problem === 'index' ? { 'X-Robots-Tag': 'index' } : {});
    case '/cari':
      assert.equal(url.searchParams.get('q'), 'keripik');
      return guarded('<a href="/produk/keripik-singkong">Keripik Singkong</a>');
    case '/produk/keripik-singkong': return guarded('Keripik Singkong');
    case '/produk/fixture-tidak-ada': return guarded('Tidak ditemukan',404);
    case '/akun/pesanan': return guarded(null,302,{ Location:'/masuk?lanjut=%2Fakun%2Fpesanan', 'Cache-Control':'private,no-store' });
    default: assert.fail('Unexpected smoke request: ' + url.pathname);
  }
};

test('menghentikan eksekusi sebelum jaringan jika origin bukan staging', async () => {
  await assert.rejects(stagingSmoke({ ...env, PASAR_STAGING_ORIGIN: 'https://pasar.example.com' },
    () => assert.fail('Tidak boleh mengirim request.')), /origin HTTPS/);
});
test('memblokir staging jika API terbuka sebelum mengirim token', async () => {
  await assert.rejects(stagingSmoke(env,routes('public')), /Access tidak memblokir/);
});
test('memeriksa SSR, login gate dan konfigurasi pada respons fiktif', async () => {
  assert.equal((await stagingSmoke(env,routes())).length,4);
});
test('menolak Firebase yang salah, indexable, atau tautan SID yang aktif', async () => {
  await assert.rejects(stagingSmoke(env,routes('identity')), /Firebase bukan project/);
  await assert.rejects(stagingSmoke(env,routes('index')), /Noindex tidak ada/);
  await assert.rejects(stagingSmoke(env,routes('sid')), /Tautan SID/);
});
