import assert from 'node:assert/strict';
import { existsSync, mkdirSync } from 'node:fs';
import { test } from 'node:test';
import { chromium, expect } from '@playwright/test';
import { runtime } from './harness.mjs';

test('responsive storefront, keyboard navigation, cart and checkout', {timeout:420_000}, async (test) => {
  const instance = await runtime();
  test.after(() => instance.close());
  const executablePath = existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined;
  const browser = await chromium.launch({executablePath});
  test.after(() => browser.close());
  const {base,users} = instance;
  const screenshotDirectory = 'test-results';
  mkdirSync(screenshotDirectory,{recursive:true});
  const desktop = await browser.newPage({viewport:{width:1440,height:1000}});
  await desktop.goto(base);
  await expect(desktop.getByRole('heading',{name:'Belanja dekat, dukung usaha lokal.'})).toBeVisible();
  await desktop.screenshot({path:screenshotDirectory+'/desktop.png',fullPage:true});
  await desktop.close();

  await test.test('catalog filters, empty results and reset work without JavaScript', async () => {
    const catalog = await browser.newPage({ viewport: { width: 360, height: 800 }, javaScriptEnabled: false });
    try {
      const products = catalog.getByRole('region', { name: 'Daftar produk' });
      const names = products.getByRole('heading', { level: 3 });
      const filters = catalog.getByRole('button', { name: 'Tampilkan', exact: true });
      const response = await catalog.goto(base + '/cari?q=keripik');
      assert.equal(response.status(), 200);
      await expect(names).toHaveText(['Keripik Singkong']);

      await catalog.getByLabel('Kategori', { exact: true }).selectOption('minuman');
      await catalog.getByLabel('Toko', { exact: true }).selectOption('dapur-melati');
      await catalog.getByLabel('Urutkan', { exact: true }).selectOption('price_desc');
      await filters.click();
      await expect(products.getByRole('heading', { name: 'Produk belum ditemukan' })).toBeVisible();
      await expect(names).toHaveCount(0);
      assert.equal(new URL(catalog.url()).searchParams.get('q'), 'keripik');
      await expect(catalog.getByLabel('Kategori', { exact: true })).toHaveValue('minuman');
      await expect(catalog.getByLabel('Toko', { exact: true })).toHaveValue('dapur-melati');
      await expect(catalog.getByLabel('Urutkan', { exact: true })).toHaveValue('price_desc');

      await catalog.getByRole('link', { name: 'Bersihkan filter' }).click();
      await expect(names).toHaveCount(4);
      assert.equal(new URL(catalog.url()).search, '');
      await catalog.getByLabel('Toko', { exact: true }).selectOption('dapur-melati');
      await catalog.getByLabel('Urutkan', { exact: true }).selectOption('price_desc');
      await filters.click();
      await expect(names).toHaveText(['Kopi Bubuk Desa', 'Keripik Singkong']);
      assert.equal(await catalog.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true);
    } finally {
      await catalog.close();
    }
  });

  const page = await browser.newPage({viewport:{width:360,height:800},isMobile:true,hasTouch:true});
  const scriptErrors = [];
  page.on('pageerror',(error) => { scriptErrors.push(error.message); console.error('Browser error:',error.message); });
  page.on('console',(message) => { if (message.type() === 'error') console.error('Browser console:',message.text()); });
  page.on('requestfailed',(request) => console.error('Browser request failed:',request.method(),new URL(request.url()).pathname,request.failure()?.errorText));
  await page.goto(base);
  await page.keyboard.press('Tab');
  await expect(page.getByRole('link',{name:'Lewati ke konten'})).toBeFocused();
  await page.getByRole('link',{name:'Lewati ke konten'}).blur();
  for (const width of [320,360,390,430,768,1024,1440]) {
    await page.setViewportSize({width,height:800});
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),true,'Horizontal overflow at '+width);
  }
  await page.setViewportSize({width:360,height:800});
  await page.screenshot({path:screenshotDirectory+'/mobile.png',fullPage:true});
  await page.getByRole('link',{name:'Keripik Singkong',exact:true}).click();
  const variant = page.getByLabel('Varian');
  await expect(variant).toBeEnabled();
  await expect(page.getByText('Rp8.000',{exact:true})).toBeVisible();
  await variant.selectOption('demo-var-2');
  await expect(variant).toHaveValue('demo-var-2');
  await expect(page.getByText('Rp9.000',{exact:true})).toBeVisible();
  await variant.selectOption('demo-var-1');
  await expect(page.getByText('Rp8.000',{exact:true})).toBeVisible();
  await variant.selectOption('demo-var-2');
  await expect(page.getByText('Rp9.000',{exact:true})).toBeVisible();
  await page.getByRole('button',{name:'Tambah ke keranjang'}).click();
  await expect(page.getByText('Produk ditambahkan ke keranjang.')).toBeVisible();
  await page.getByRole('link',{name:'Lihat keranjang'}).click();
  await expect(page.getByRole('heading',{name:'Dapur Melati'})).toBeVisible();
  await page.getByRole('link',{name:'Checkout toko ini'}).click();
  await expect(page.getByRole('heading',{name:'Masuk ke Pasar Desa'})).toBeVisible();
  const buyer=users['test-buyer-1'];
  const cookieOrigin = base.replace('http:','https:')+'/';
  await page.context().addCookies([
    {name:'__Host-pasar_session',value:buyer.token,url:cookieOrigin,secure:true,httpOnly:true,sameSite:'Lax'},
    {name:'__Host-pasar_csrf',value:buyer.csrf,url:cookieOrigin,secure:true,sameSite:'Lax'},
  ]);
  await page.goto(base+'/checkout?toko=demo-store-1');
  await expect(page.getByRole('heading',{name:'Checkout'})).toBeVisible();
  await page.getByLabel('Nomor HP').fill('08000000000');
  await page.getByRole('button',{name:/Buat pesanan/}).click();
  await expect(page.getByRole('heading',{name:'Detail pesanan'})).toBeVisible();
  await expect(page.getByText('Menunggu konfirmasi toko',{exact:true}).first()).toBeVisible();
  assert.deepEqual(scriptErrors,[]);
  const orderPath = new URL(page.url()).pathname;
  const orderId = orderPath.split('/').at(-1);
  assert.ok(orderPath.startsWith('/akun/pesanan/') && orderId);

  await test.test('visual evidence across public, buyer, seller and admin routes', async () => {
    const groups = [
      [null, [
        '/', '/produk', '/cari?q=keripik', '/cari?q=tidak-ada-hasil',
        '/kategori/makanan', '/produk/keripik-singkong', '/produk/pisang-kepok',
        '/toko', '/toko/dapur-melati', '/keranjang', '/masuk', '/tentang',
        '/panduan', '/bantuan', '/privasi', '/ketentuan', ['/produk/tidak-ada',404]
      ]],
      ['test-buyer-1', ['/akun', '/akun/pesanan', orderPath, '/akun/notifikasi',
        '/akun/pengajuan-toko', '/checkout?toko=demo-store-1', ['/admin',403]]],
      ['demo-seller-1', ['/jual', '/jual/produk', '/jual/produk/baru',
        '/jual/produk/demo-product-1', '/jual/pesanan', '/jual/pesanan/'+orderId,
        '/jual/laporan', '/jual/toko', [orderPath,404]]],
      ['test-admin', ['/admin', '/admin/verifikasi', '/admin/toko',
        '/admin/produk', '/admin/kategori', '/admin/wilayah',
        '/admin/laporan', '/admin/audit']],
    ];
    let checked = 0;
    for (const [role,routes] of groups) {
      const audit = await browser.newPage({viewport:{width:360,height:800}});
      const errors = [];
      audit.on('pageerror',(error) => errors.push(error.message));
      try {
        if (role) {
          const fixture = users[role];
          await audit.context().addCookies([
            {name:'__Host-pasar_session',value:fixture.token,url:cookieOrigin,secure:true,httpOnly:true,sameSite:'Lax'},
            {name:'__Host-pasar_csrf',value:fixture.csrf,url:cookieOrigin,secure:true,sameSite:'Lax'},
          ]);
        }
        for (const route of routes) {
          const [path,want] = Array.isArray(route) ? route : [route,200];
          const response = await audit.goto(base+path);
          assert.equal(response?.status(),want,role+' '+path);
          await expect(audit.getByRole('main')).toBeVisible();
          if (want !== 200) await expect(audit.getByRole('heading',{level:1})).toHaveCount(1);
          if (role === 'demo-seller-1' && path === '/jual/produk/demo-product-1') await expect(audit.getByText('Stok dipesan',{exact:true})).toBeVisible();
          if (path === '/panduan') {
            const cta = audit.getByRole('link',{name:'Cari produk',exact:true});
            await expect(cta).toBeVisible();
            await expect(cta).toHaveCSS('color','rgb(255, 255, 255)');
            await expect(cta).toHaveAttribute('href','/produk');
          }
          if (want === 403) {
            await expect(audit.getByRole('heading',{name:'Akses tidak diizinkan'})).toBeVisible();
            await expect(audit.getByRole('navigation',{name:'Pengelola',exact:true})).toHaveCount(0);
          }
          for (const width of [360,768,1440]) {
            await audit.setViewportSize({width,height:900});
            const overflow = await audit.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
            assert.equal(overflow,false,'Horizontal overflow: '+role+' '+path+' '+width);
            const screen = (role||'public')+'-'+(path.replace(/[^a-z0-9]+/gi,'-').replace(/^-|-$/g,'')||'home')+'-'+width+'.png';
            await audit.screenshot({path:screenshotDirectory+'/'+screen,fullPage:true,animations:'disabled'});
            checked++;
          }
        }
        assert.deepEqual(errors,[],String(role));
      } finally { await audit.close(); }
    }
    console.log('Visual route/viewport checks:', checked);
  });
});
