import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { test } from 'node:test';
import { runtime } from './harness.mjs';

test('Cloudflare Workers, D1 and R2 marketplace flows', {timeout:420_000}, async (test) => {
  const apiOnly = process.env.PASAR_API_ONLY === '1';
  const instance = await runtime({apiOnly});
  test.after(() => instance.close());
  const {api,base} = instance;
  const buyer = 'test-buyer-1';
  const other = 'test-buyer-2';
  const seller = 'demo-seller-1';
  const admin = 'test-admin';
  const submit = (path,user,body,key) => api(path,{user,method:'POST',body,key});
  const checkout = (variant='demo-var-1',quantity=1) => ({
    store_id:'demo-store-1',fulfillment:'pickup',area_id:null,items:[{variant_id:variant,quantity}],
  });
  const recipient = {name:'Pembeli Fiktif',phone:'08000000000'};
  const getQuote = async (user,input) => {
    const response = await submit('/checkout/quote',user,input);
    assert.equal(response.status,200,JSON.stringify(response));
    return {...input,recipient,quote_fingerprint:response.data.quote_fingerprint};
  };
  let won;
  let winningBuyer;
  let key;
  let payload;

  await test.test('SSR, canonical, search, pagination and owner-only pages', async () => {
    if (!apiOnly) {
    const home = await fetch(base+'/');
    assert.equal(home.status,200,await home.clone().text().then((body) => body.slice(0,400)));
    assert.match(await home.text(),/Keripik Singkong/);
    const product = await fetch(base+'/produk/keripik-singkong');
    assert.equal(product.status,200);
    assert.match(product.headers.get('x-robots-tag'),/noindex/);
    const markup = await product.text();
    assert.match(markup,/application\/ld\+json/);
    assert.match(markup,/Rp8\.000/);
    assert.equal((await fetch(base+'/produk/missing')).status,404);
    assert.match(await (await fetch(base+'/sitemap.xml')).text(),/\/produk\/keripik-singkong/);
    assert.equal((await fetch(base+'/akun/pesanan',{redirect:'manual'})).status,302);
    }
    const first = await api('/catalog/products?sort=discovery&limit=2');
    assert.deepEqual(first.data.map(item => item.slug), ['keripik-singkong','beras-lokal']);
    const rest = await api('/catalog/products?sort=discovery&limit=2&cursor='+first.page.next_cursor);
    assert.deepEqual(rest.data.map(item => item.slug), ['kopi-bubuk-desa','pisang-kepok']);
    assert.equal(rest.page.next_cursor,null);
    const search = await api('/catalog/products?q=keripik');
    assert.deepEqual(search.data.map((row) => row.slug),['keripik-singkong']);
    const sorted = await api('/catalog/products?limit=1&sort=price_asc');
    const more = await api('/catalog/products?limit=1&sort=price_asc&cursor='+sorted.page.next_cursor);
    assert.ok(more.data[0].price_idr >= sorted.data[0].price_idr);
    assert.notEqual(more.data[0].id,sorted.data[0].id);
    assert.equal((await api('/admin/summary',{user:buyer})).status,403);
    assert.equal((await api('/seller/products/demo-product-2',{user:'demo-seller-2'})).status,404);
  });

  await test.test('CSRF, invalid identity token, concurrent stock, replay and privacy', async () => {
    assert.equal((await api('/checkout/quote',{user:buyer,method:'POST',body:checkout(),csrf:false})).status,403);
    assert.equal((await api('/checkout/quote',{user:buyer,method:'POST',body:checkout(),origin:'https://example.invalid'})).status,403);
    assert.equal((await submit('/auth/session',undefined,{id_token:'invalid'})).status,401);
    const [left,right] = await Promise.all([getQuote(buyer,checkout()),getQuote(other,checkout())]);
    const keys = [randomUUID(),randomUUID()];
    const results = await Promise.all([submit('/orders',buyer,left,keys[0]),submit('/orders',other,right,keys[1])]);
    assert.deepEqual(results.map((row) => row.status).sort(),[201,409],JSON.stringify(results));
    const index = results.findIndex((row) => row.status===201);
    won = results[index].data;
    winningBuyer = [buyer,other][index];
    key = keys[index];
    payload = [left,right][index];
    assert.equal(won.total_idr,8000);
    assert.equal(won.payment_status,'unpaid');
    assert.equal((await api('/orders/'+won.id,{user:[other,buyer][index]})).status,404);
    assert.equal((await api('/seller/orders/'+won.id,{user:'demo-seller-2'})).status,404);
    const replay = await submit('/orders',winningBuyer,payload,key);
    assert.equal(replay.status,200);
    assert.equal(replay.data.id,won.id);
    assert.equal((await api('/orders/recovery',{user:winningBuyer,key})).data.id,won.id);
    assert.equal((await submit('/orders',winningBuyer,{...payload,recipient:{...recipient,name:'Nama berubah'}},key)).problem.code,'IDEMPOTENCY_CONFLICT');
  });

  await test.test('release once, price changes, delivery and cash completion', async () => {
    const cancelled = await submit('/orders/'+won.id+'/cancel',winningBuyer,{version:won.version});
    assert.equal(cancelled.status,200,JSON.stringify(cancelled));
    assert.equal(cancelled.data.payment_status,'void');
    assert.equal((await submit('/orders/'+won.id+'/cancel',winningBuyer,{version:won.version})).status,409);
    const available = await api('/catalog/products/keripik-singkong');
    assert.equal(available.data.variants.find((row) => row.id==='demo-var-1').stock,1);
    const stale = await getQuote(buyer,checkout());
    instance.sql("UPDATE product_variants SET price_idr=9000 WHERE id='demo-var-1';");
    const changed = await submit('/orders',buyer,stale,randomUUID());
    assert.equal(changed.status,409);
    assert.equal(changed.problem.fields.quote.total_idr,9000);
    const allAreas = await api('/catalog/areas');
    assert.equal(allAreas.data.filter(area => area.bps_code).length,15);
    const hamlets = allAreas.data.filter(area => area.parent_name);
    assert.equal(hamlets.length,73);
    assert.equal(hamlets.find(area => area.name==='Lambanggelun · Bojongireng').reference_road_m,3100);
    assert.equal(hamlets.find(area => area.name==='Lambanggelun · Panumbangan').reference_travel_min,null);
    assert.equal(hamlets.find(area => area.name==='Lambanggelun · Silereng').reference_road_m,null);
    instance.sql("UPDATE store_delivery SET road_m=4200,travel_min=18,per_km_idr=1000,per_min_idr=100 WHERE area_id='demo-area'");
    const input = {...checkout('demo-var-3'),fulfillment:'delivery',area_id:'demo-area'};
    assert.equal((await submit('/checkout/quote',buyer,input)).data.delivery_fee_idr,9000);
    const quoted = await getQuote(buyer,input);
    const created = await submit('/orders',buyer,{...quoted,recipient:{...recipient,address:'Alamat uji dan patokan',pin:{latitude:-7.12,longitude:109.563}}},randomUUID());
    assert.equal(created.status,201,JSON.stringify(created));
    assert.equal(created.data.total_idr,24000);
    assert.equal(created.data.delivery_latitude,-7.12);
    assert.equal(created.data.delivery_longitude,109.563);
    instance.sql("UPDATE store_delivery SET road_m=NULL,travel_min=NULL,per_km_idr=0,per_min_idr=0 WHERE area_id='demo-area'");
    const path = '/seller/orders/'+created.data.id+'/transition';
    let version = created.data.version;
    for (const action of ['accept','prepare','dispatch','complete']) {
      const response = await submit(path,seller,{version,action,confirmed:action==='complete'});
      assert.equal(response.status,200,JSON.stringify(response));
      assert.equal(response.data.payment_status,action==='complete' ? 'paid' : 'unpaid');
      version = response.data.version;
    }
    assert.ok((await api('/seller/summary',{user:seller})).data.sales_idr>=18000);
  });

  await test.test('directional routes, admin access and stale updates', async () => {
    const path = '/admin/direct-routes';
    const route = {origin_id:'dusun-lambanggelun-bojongireng',destination_id:'dusun-lambanggelun-sasak',
      road_m:2300,travel_min:6,remove:false};
    assert.equal((await submit(path,seller,route)).status,403);
    assert.equal((await submit(path,admin,{...route,destination_id:route.origin_id})).status,422);
    const created = await submit(path,admin,route);
    assert.equal(created.status,200,JSON.stringify(created));
    const areas = (await api('/catalog/areas')).data;
    assert.equal(areas.find(a => a.id===route.origin_id).direct_routes[0].road_m,2300);
    assert.deepEqual(areas.find(a => a.id===route.destination_id).direct_routes,[]);
    const updated = await submit(path,admin,{...route,revision:created.data.revision,road_m:2500});
    assert.equal(updated.status,200);
    assert.equal((await submit(path,admin,{...route,revision:created.data.revision,remove:true})).status,409);
    assert.equal((await submit(path,admin,{...route,revision:updated.data.revision,remove:true})).status,200);
  });

  await test.test('onboarding, moderation, media sanitation and inventory', async () => {
    const applicant = 'test-applicant';
    const route = {
      area_id:'dusun-lambanggelun-sasak', fee_idr:2000, per_km_idr:1000, per_min_idr:100,
      via_center:true, road_m:5400, travel_min:13,
    };
    const application = {
      name:'Warung Uji', description:'Deskripsi usaha pengujian.', public_location:'Lambanggelun',
      pickup:true, pickup_instructions:'Ambil setelah toko menerima pesanan',
      origin_area_id:'dusun-lambanggelun-bojongireng', areas:[route],
    };
    const wrongOrigin = await submit('/stores/applications',applicant,{...application,origin_area_id:'bps-3326020014'});
    assert.equal(wrongOrigin.status,422);
    const mismatch = await submit('/stores/applications',applicant,{...application,areas:[{...route,road_m:100}]});
    assert.equal(mismatch.status,409);
    const applied = await submit('/stores/applications',applicant,application);
    assert.equal(applied.data.origin_area_id,application.origin_area_id);
    assert.equal(applied.data.areas[0].via_center,1);
    assert.equal(applied.data.status,'pending',JSON.stringify(applied));
    assert.equal((await api('/catalog/stores/'+applied.data.slug)).status,404);
    const approved = await submit('/admin/stores/'+applied.data.id+'/decision',admin,{action:'approve',version:applied.data.version});
    assert.equal(approved.data.status,'active');
    assert.equal((await api('/catalog/stores/'+applied.data.slug)).status,200);
    const service = await api('/catalog/fulfillment/'+applied.data.id);
    assert.equal(service.data.areas[0].fee_idr,9000);
    const image = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNQiXYGAAFpAMMbNxCuAAAAAElFTkSuQmCC','base64');
    assert.equal((await submit('/seller/media',applicant,Buffer.from('<svg></svg>'))).status,422);
    const media = await submit('/seller/media',applicant,image);
    assert.equal(media.status,201,JSON.stringify(media));
    assert.equal((await api('/seller/media/'+media.data.media_id,{user:seller})).status,404);
    const draft = await submit('/seller/products',applicant,{name:'Kue Uji',description:'Kue pengujian katalog',category_id:'makanan',
      variants:[{label:'Standar',price_idr:1000,stock:3}],images:[{media_id:media.data.media_id,alt_text:'Foto pengujian'}]});
    assert.equal(draft.data.status,'draft',JSON.stringify(draft));
    const published = await submit('/seller/products/'+draft.data.id+'/publish',applicant,{version:draft.data.version});
    assert.equal(published.data.status,'published',JSON.stringify(published));
    const product = await api('/catalog/products/'+draft.data.slug);
    assert.equal(product.data.stock,3);
    const imageUrl = new URL(product.data.image,base);
    assert.equal(imageUrl.origin,base);
    assert.equal((await fetch(imageUrl)).headers.get('content-type'),'image/jpeg');
    assert.ok((await api('/catalog/sitemap?limit=50')).data.some((row) => row.path === '/produk/'+draft.data.slug));
    const adjusted = await submit('/seller/variants/'+draft.data.variants[0].id+'/adjust-stock',applicant,
      {delta:-1,version:published.data.variants[0].version,reason:'Tes stok',idempotency_key:randomUUID()});
    assert.equal(adjusted.data.stock,2);
    assert.equal((await submit('/admin/products/'+draft.data.id+'/moderate',admin,{version:published.data.version,action:'block',reason:'Moderasi uji'})).data.status,'blocked');
    assert.equal((await api('/catalog/products/'+draft.data.slug)).status,404);
    assert.equal((await fetch(imageUrl,{cache:'no-store'})).status,404);
    assert.ok(!(await api('/catalog/sitemap?limit=50')).data.some((row) => row.path === '/produk/'+draft.data.slug));
    assert.ok((await api('/admin/audit',{user:admin})).data.length>=2);
  });

  await test.test('reject, illegal transitions, notifications and suspended store rules', async () => {
    const input = checkout('demo-var-2');
    const stock = async () => (await api('/catalog/products/keripik-singkong')).data.variants.find((row) => row.id==='demo-var-2').stock;
    const initial = await stock();
    const created = await submit('/orders',buyer,await getQuote(buyer,input),randomUUID());
    assert.equal(created.status,201,JSON.stringify(created));
    const order = created.data;
    const path = '/seller/orders/'+order.id+'/transition';
    assert.equal(await stock(),initial-1);
    const illegal = await submit(path,seller,{version:order.version,action:'complete',confirmed:true});
    assert.equal(illegal.status,409);
    assert.equal(illegal.problem.code,'INVALID_TRANSITION');
    const notice = (await api('/notifications',{user:seller})).data.find((row) => row.resource_id===order.id && row.kind==='order_new');
    assert.ok(notice);
    assert.equal(typeof notice.product_name,'string');
    assert.ok(!('image_key' in notice));
    const unread = (await api('/notifications/unread',{user:seller})).data.unread;
    const firstNoticePage = await api('/notifications?limit=1',{user:seller});
    assert.equal(firstNoticePage.status,200);
    assert.ok(firstNoticePage.page.next_cursor);
    const nextNoticePage = await api('/notifications?limit=1&cursor='+encodeURIComponent(firstNoticePage.page.next_cursor),{user:seller});
    assert.equal(nextNoticePage.status,200,JSON.stringify(nextNoticePage));
    assert.equal(nextNoticePage.data.length,1);
    assert.notEqual(nextNoticePage.data[0].id,firstNoticePage.data[0].id);
    const noticePath = '/notifications/'+encodeURIComponent(notice.id)+'/read';
    assert.equal((await submit(noticePath,other,{})).status,404);
    assert.equal((await submit(noticePath,seller,{})).status,200);
    assert.equal((await api('/notifications/unread',{user:seller})).data.unread,unread-1);
    assert.equal((await submit('/notifications/'+notice.id+'/read',seller,{})).status,200);
    assert.equal((await api('/notifications/unread',{user:seller})).data.unread,unread-1);
    assert.equal((await submit('/notifications/'+encodeURIComponent(notice.id).replaceAll('%3A','%3a')+'/read',seller,{})).status,200);
    assert.equal((await submit('/notifications/'+encodeURIComponent(notice.id+'/extra')+'/read',seller,{})).status,404);
    assert.equal((await submit(path,seller,{version:order.version,action:'reject'})).status,422);
    const rejected = await submit(path,seller,{version:order.version,action:'reject',reason:'Stok fisik tidak tersedia'});
    assert.equal(rejected.status,200,JSON.stringify(rejected));
    assert.equal(rejected.data.status,'rejected');
    assert.equal(rejected.data.payment_status,'void');
    assert.equal(await stock(),initial);
    assert.equal((await submit(path,seller,{version:rejected.data.version,action:'reject',reason:'Percobaan ulang'})).status,409);
    assert.equal(await stock(),initial);
    assert.ok((await api('/notifications',{user:buyer})).data.some((row) => row.resource_id===order.id && row.kind==='order_rejected'));

    const ongoing = await submit('/orders',buyer,await getQuote(buyer,input),randomUUID());
    assert.equal(ongoing.status,201,JSON.stringify(ongoing));
    const activePath = '/seller/orders/'+ongoing.data.id+'/transition';
    const accepted = await submit(activePath,seller,{version:ongoing.data.version,action:'accept'});
    assert.equal(accepted.status,200,JSON.stringify(accepted));
    const pending = await submit('/orders',other,await getQuote(other,input),randomUUID());
    assert.equal(pending.status,201,JSON.stringify(pending));
    const decisionPath = '/admin/stores/demo-store-1/decision';
    const suspended = await submit(decisionPath,admin,{version:1,action:'suspend',reason:'Pengujian moderasi toko'});
    assert.equal(suspended.status,200,JSON.stringify(suspended));
    assert.equal((await api('/catalog/stores/dapur-melati')).status,404);
    assert.equal((await api('/catalog/products/keripik-singkong')).status,404);
    assert.equal((await submit('/checkout/quote',buyer,input)).status,409);
    const pendingPath = '/seller/orders/'+pending.data.id+'/transition';
    assert.equal((await submit(pendingPath,seller,{version:pending.data.version,action:'accept'})).status,409);
    const released = await submit(pendingPath,seller,{version:pending.data.version,action:'reject',reason:'Toko ditangguhkan'});
    assert.equal(released.status,200,JSON.stringify(released));
    let version = accepted.data.version;
    for (const action of ['prepare','ready','complete']) {
      const moved = await submit(activePath,seller,{version,action,confirmed:action==='complete'});
      assert.equal(moved.status,200,JSON.stringify(moved));
      version = moved.data.version;
    }
    const reinstated = await submit(decisionPath,admin,{version:suspended.data.version,action:'reinstate'});
    assert.equal(reinstated.status,200,JSON.stringify(reinstated));
    assert.equal(await stock(),initial-1);
  });

  await test.test('private cache, logout revocation and expired sessions', async () => {
    assert.equal((await api('/me')).status,401);
    const profile = await api('/me',{user:buyer});
    assert.equal(profile.status,200);
    assert.match(profile.headers.get('cache-control'),/no-store/i);
    if (!apiOnly) {
      const page = await fetch(base+'/akun/pesanan',{redirect:'manual'});
      assert.match(page.headers.get('cache-control'),/no-store/i);
      assert.match(page.headers.get('x-robots-tag'),/noindex/i);
    }
    assert.equal((await api('/auth/session',{user:buyer,method:'DELETE',csrf:false})).status,403);
    assert.equal((await api('/me',{user:buyer})).status,200);
    const logout = await api('/auth/session',{user:buyer,method:'DELETE'});
    assert.equal(logout.status,200);
    assert.equal(logout.data.signed_in,false);
    assert.equal((await api('/me',{user:buyer})).status,401);
    assert.equal((await api('/orders',{user:buyer})).status,401);
    assert.equal((await api('/me',{user:other})).status,200);
    instance.sql("UPDATE sessions SET expires_at=0 WHERE user_id='test-buyer-2';");
    assert.equal((await api('/me',{user:other})).status,401);
    assert.equal((await api('/orders',{user:other})).status,401);
  });
});
