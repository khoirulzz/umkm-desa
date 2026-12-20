import assert from 'node:assert/strict';
import { existsSync, mkdirSync } from 'node:fs';
import { test } from 'node:test';
import { chromium, expect } from '@playwright/test';
import { runtime } from './harness.mjs';

test('responsive storefront, keyboard navigation, cart and checkout', {timeout:420_000}, async (test) => {
  const instance = await runtime();
  test.after(() => instance.close());
  const executablePath = process.env.CHROMIUM_PATH || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined);
  const browser = await chromium.launch({executablePath});
  test.after(() => browser.close());
  const {base,users} = instance;
  const screenshotDirectory = 'test-results';
  mkdirSync(screenshotDirectory,{recursive:true});
  const desktop = await browser.newPage({viewport:{width:1440,height:1000}});
  await desktop.goto(base);
  await expect(desktop.getByRole('heading',{name:'Terbaru dari UMKM'})).toBeVisible();
  await desktop.screenshot({path:screenshotDirectory+'/desktop.png',fullPage:true});
  await desktop.close();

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
  assert.ok((await page.locator('.product-grid').boundingBox()).y < 320);
  assert.ok((await page.locator('.category-grid').boundingBox()).height < 86);
  await page.getByRole('button',{name:'Pilih varian Keripik Singkong'}).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await page.getByRole('dialog').getByRole('button',{name:/Pedas/}).click();
  await expect(page.getByRole('link',{name:'Keranjang, 1 barang'})).toBeVisible();
  await page.getByRole('button',{name:'Tambah Beras Lokal'}).click();
  await expect(page.getByRole('link',{name:'Keranjang, 2 barang'})).toBeVisible();
  await page.evaluate(() => localStorage.removeItem('pasar.cart.v1'));
  await page.getByRole('link',{name:'Keripik Singkong',exact:true}).click();
  const variant = page.getByRole('combobox',{name:/Varian/});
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
  await page.goto(base);
  await page.locator('footer').scrollIntoViewIfNeeded();
  await expect(page.getByRole('heading',{name:'Terakhir dilihat'})).toBeVisible();
  await page.getByRole('button',{name:'Hapus riwayat'}).click();
  await expect(page.getByRole('heading',{name:'Terakhir dilihat'})).toHaveCount(0);
  await page.goto(base+'/produk');
  await page.getByRole('button',{name:'Filter dan urutkan'}).click();
  await expect(page.locator('select[name="sort"]')).toBeVisible();
  await page.goto(base+'/akun');
  await page.locator('a[href="#profil"]').click();
  await expect(page.locator('#profil input[autocomplete=name]')).toBeVisible();
  await page.locator('a[href="/akun/pesanan?status=pending"]').click();
  await expect(page.locator('.order-entry').first()).toContainText('Keripik Singkong');
  const notices = page.waitForResponse(response => response.url().endsWith('/api/v1/notifications'));
  await page.goto(base+'/akun/notifikasi');
  assert.equal((await notices).status(),200);
  await page.waitForLoadState('networkidle');
  await expect(page.locator('.inbox-tabs')).toBeVisible();
  const seller = users['demo-seller-1'];
  await page.context().addCookies([
    {name:'__Host-pasar_session',value:seller.token,url:cookieOrigin,secure:true,httpOnly:true,sameSite:'Lax'},
    {name:'__Host-pasar_csrf',value:seller.csrf,url:cookieOrigin,secure:true,sameSite:'Lax'},
  ]);
  const direct = await instance.api('/admin/direct-routes',{method:'POST',user:'test-admin',body:{
    origin_id:'dusun-lambanggelun-bojongireng',destination_id:'dusun-lambanggelun-sasak',road_m:2300,travel_min:6,remove:false,
  }});
  assert.equal(direct.status,200);
  await page.goto(base+'/jual/toko');
  await page.waitForLoadState('networkidle');
  await page.getByLabel(/Dusun asal toko/).selectOption('dusun-lambanggelun-bojongireng');
  await page.getByLabel(/Tambah desa atau dusun/).selectOption('dusun-lambanggelun-sasak');
  const zone = page.locator('section.stack.border-t').filter({hasText:'Lambanggelun · Sasak'});
  await zone.getByLabel('Hitung dari rute').check();
  await expect(zone.getByLabel('Jarak jalan (km)')).toHaveValue('2.3');
  await expect(zone.getByLabel('Waktu tempuh (menit)')).toHaveValue('6');
  assert.deepEqual(scriptErrors,[]);
});
