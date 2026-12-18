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
    const input = {...checkout('demo-var-3'),fulfillment:'delivery',area_id:'demo-area'};
    const quoted = await getQuote(buyer,input);
    const created = await submit('/orders',buyer,{...quoted,recipient:{...recipient,address:'Alamat uji dan patokan'}},randomUUID());
    assert.equal(created.status,201,JSON.stringify(created));
    assert.equal(created.data.total_idr,18000);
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

  await test.test('onboarding, moderation, media sanitation and inventory', async () => {
    const applicant = 'test-applicant';
    const applied = await submit('/stores/applications',applicant,{name:'Warung Uji',description:'Deskripsi usaha pengujian.',
      public_location:'Lambanggelun',pickup:true,pickup_instructions:'Ambil setelah toko menerima pesanan',areas:[]});
    assert.equal(applied.data.status,'pending',JSON.stringify(applied));
    assert.equal((await api('/catalog/stores/'+applied.data.slug)).status,404);
    const approved = await submit('/admin/stores/'+applied.data.id+'/decision',admin,{action:'approve',version:applied.data.version});
    assert.equal(approved.data.status,'active');
    assert.equal((await api('/catalog/stores/'+applied.data.slug)).status,200);
    const image = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNQiXYGAAFpAMMbNxCuAAAAAElFTkSuQmCC','base64');
    assert.equal((await submit('/seller/media',applicant,Buffer.from('<svg></svg>'))).status,422);
    const media = await submit('/seller/media',applicant,image);
    assert.equal(media.status,201,JSON.stringify(media));
    assert.equal((await api('/seller/media/'+media.data.media_id,{user:seller})).status,404);
    const draft = await submit('/seller/products',applicant,{name:'Kue Uji',description:'Kue pengujian katalog',category_id:'makanan',
      variants:[{label:'Standar',price_idr:1000,stock:3}],images:[{media_id:media.data.media_id,alt_text:'Foto pengujian'}]});
    assert.equal(draft.data.status,'draft',JSON.stringify(draft));
    const privateImage = new URL('/api/v1/media/lambanggelun/'+applied.data.id+'/'+media.data.media_id+'.jpg',base);
    assert.equal((await fetch(privateImage)).status,404);
    assert.equal((await fetch(new URL(media.data.preview_url,base))).status,401);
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

  await test.test('scheduled expiry releases only overdue orders and never releases stock twice', async () => {
    const input = checkout('demo-var-2');
    const stock = async () => (await api('/catalog/products/keripik-singkong')).data.variants.find((row) => row.id==='demo-var-2').stock;
    const initial = await stock();
    const create = async (user) => {
      const response = await submit('/orders',user,await getQuote(user,input),randomUUID());
      assert.equal(response.status,201,JSON.stringify(response));
      return response.data;
    };
    const overdue = await create(buyer);
    const fresh = await create(other);
    assert.equal(await stock(),initial-2);

    // Advance just this fixture's deadline, without bypassing the Worker transition.
    assert.match(overdue.id,/^[a-zA-Z0-9_-]+$/);
    instance.sql("UPDATE orders SET confirm_by=" + (Date.now()-1000) + " WHERE id='" + overdue.id + "';");
    const readOrder = async (id,user) => {
      const response = await api('/orders/'+id,{user});
      assert.equal(response.status,200,JSON.stringify(response));
      return response.data;
    };
    assert.equal((await readOrder(overdue.id,buyer)).status,'pending');

    // Wrangler's local-only Explorer targets the Rust Worker even when Astro is first.
    const runCron = async () => {
      const response = await fetch(base+'/cdn-cgi/local/explorer/api/local/scheduled?worker=pasar-api-local',{
        method:'POST',headers:{'Content-Type':'application/json'},
        body:JSON.stringify({cron:'*/10 * * * *'}),signal:AbortSignal.timeout(15_000),
      });
      assert.ok(response.ok,(await response.text()).slice(0,500));
    };
    await runCron();
    const expired = await readOrder(overdue.id,buyer);
    assert.equal(expired.status,'expired');
    assert.equal(expired.payment_status,'void');
    assert.equal(expired.version,overdue.version+1);
    assert.equal((await readOrder(fresh.id,other)).status,'pending');
    assert.equal(await stock(),initial-1);

    await runCron();
    assert.equal((await readOrder(overdue.id,buyer)).version,expired.version);
    assert.equal((await readOrder(fresh.id,other)).status,'pending');
    assert.equal(await stock(),initial-1);
    assert.equal((await submit('/orders/'+fresh.id+'/cancel',other,{version:fresh.version})).status,200);
    assert.equal(await stock(),initial);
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

async function verifyPrivatePublishedMedia(test, environment) {
  const instance = await runtime({apiOnly:true,environment});
  test.after(() => instance.close());
  const {api,base} = instance;
  const seller = 'demo-seller-1';
  const image = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNQiXYGAAFpAMMbNxCuAAAAAElFTkSuQmCC','base64');
  const post = (path,user,body) => api(path,{user,method:'POST',body});
  const uploaded = await post('/seller/media',seller,image);
  assert.equal(uploaded.status,201,JSON.stringify(uploaded));
  const publicPath = '/api/v1/media/lambanggelun/demo-store-1/'+uploaded.data.media_id+'.jpg';
  const readPublic = () => fetch(base+publicPath,{cache:'no-store'});
  assert.equal((await readPublic()).status,404);
  assert.equal((await fetch(base+uploaded.data.preview_url)).status,401);
  assert.equal((await api('/seller/media/'+uploaded.data.media_id,{user:'demo-seller-2'})).status,404);
  const draft = await post('/seller/products',seller,{name:'Kue Foto Staging',description:'Foto pengujian di staging lokal',
    category_id:'makanan',variants:[{label:'Standar',price_idr:1000,stock:3}],
    images:[{media_id:uploaded.data.media_id,alt_text:'Foto pengujian staging'}]});
  assert.equal(draft.data?.status,'draft',JSON.stringify(draft));
  assert.equal((await readPublic()).status,404);
  const published = await post('/seller/products/'+draft.data.id+'/publish',seller,{version:draft.data.version});
  assert.equal(published.data.status,'published',JSON.stringify(published));
  const product = await api('/catalog/products/'+draft.data.slug);
  assert.equal(product.data.image,publicPath);
  assert.equal(product.data.images[0].url,publicPath);
  const delivered = await readPublic();
  assert.equal(delivered.status,200);
  assert.equal(delivered.headers.get('content-type'),'image/jpeg');
  assert.equal(delivered.headers.get('cache-control'),'private, no-store');
  assert.deepEqual([...new Uint8Array(await delivered.arrayBuffer()).slice(0,3)],[255,216,255]);
  const blocked = await post('/admin/products/'+draft.data.id+'/moderate','test-admin',
    {version:published.data.version,action:'block',reason:'Moderasi uji staging'});
  assert.equal(blocked.data.status,'blocked',JSON.stringify(blocked));
  assert.equal((await readPublic()).status,404);
}

for (const environment of ['staging','production']) {
  test(`local ${environment} simulation serves only published photos without caching`, {timeout:420_000},
    (test) => verifyPrivatePublishedMedia(test,environment));
}
