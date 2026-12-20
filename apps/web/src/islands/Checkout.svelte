<script lang="ts">
  import { MapPin, Store as Shop, ShoppingBag, ReceiptText } from '@lucide/svelte';
  import { untrack } from 'svelte';
  import { onMount } from 'svelte';
  import type { Area, CartLine, CartVariant, Order, Quote, QuoteRequest, Store, User } from '@pasar-desa/api-client';
  import { ApiError, request, money, errorMessage, track } from '../lib/browser';
  import { readCart, writeCart } from '../lib/cart';
  let { profile }: {profile:User} = $props();
  let lines = $state<CartLine[]>([]);
  let detail = $state<CartVariant[]>([]);
  let store = $state<(Store & {areas:Area[]}) | null>(null);
  let fulfillment = $state<'pickup' | 'delivery'>('pickup');
  let area = $state('');
  let name = $state(untrack(() => profile.display_name === 'Pembeli' ? '' : profile.display_name));
  let phone = $state(untrack(() => profile.phone ?? ''));
  let pin = $state<{latitude:number;longitude:number} | null>(null);
  let showMap = $state(false);
  let locationMessage = $state('');
  const selectedArea = $derived(store?.areas.find(row => row.id === area));
  function locate() {
    if (!navigator.geolocation) { locationMessage = 'Lokasi perangkat tidak tersedia.'; return; }
    locationMessage = 'Mencari lokasi…';
    navigator.geolocation.getCurrentPosition(({coords}) => {
      pin = {latitude:Number(coords.latitude.toFixed(6)),longitude:Number(coords.longitude.toFixed(6))};
      locationMessage = 'Titik lokasi ditambahkan. Periksa titiknya sebelum memesan.';
    }, () => { locationMessage = 'Lokasi tidak tersedia. Isi alamat dan patokan atau masukkan koordinat.'; }, {enableHighAccuracy:true,timeout:10000});
  }
  let address = $state('');
  let quote = $state<Quote | null>(null);
  let previousTotal = $state<number | null>(null);
  let changed = $state(false);
  let busy = $state(true);
  let unknown = $state(false);
  let fatal = $state(false);
  let error = $state('');
  let direct = false;
  let pendingKey = $state('');
  let allowResubmit = false;
  let pendingScope = '';
  type Payload = QuoteRequest & { recipient:{name:string;phone:string;address:string|null;pin?:{latitude:number;longitude:number}};quote_fingerprint:string };
  let sent = $state<Payload | null>(null);

  function pending(id: string) { return 'pasar.checkout.'+profile.id+'.'+id; }
  function clearPending() {
    if (pendingScope) sessionStorage.removeItem(pendingScope);
    pendingKey = '';
    sent = null;
    unknown = false;
  }
  function finish(order: Order) {
    clearPending();
    if (!direct) {
      try {
        const purchased = new Map(order.items.map((row) => [row.variant_id,row.quantity]));
        writeCart(readCart().map((row) => ({...row,quantity:row.quantity-(purchased.get(row.variant_id) ?? 0)})).filter((row) => row.quantity > 0));
      } catch { /* The server has already confirmed the order. */ }
    }
    location.replace('/akun/pesanan/'+encodeURIComponent(order.id));
  }
  async function recover() {
    if (!pendingKey) return;
    const result = await request<Order | null>('/orders/recovery',{key:pendingKey});
    if (result.data) finish(result.data);
    else unknown = true;
  }
  async function initialize() {
    try {
      const params = new URLSearchParams(location.search);
      const id = params.get('toko') ?? '';
      pendingScope = pending(id);
      pendingKey = sessionStorage.getItem(pendingScope) ?? '';
      const variant = params.get('varian');
      direct = Boolean(variant);
      if (pendingKey) await recover();
      const cart = variant ? [{variant_id:variant,quantity:Number(params.get('jumlah') ?? 1)}] : readCart();
      const [service,result] = await Promise.all([
        request<Store & {areas:Area[]}>('/catalog/fulfillment/'+encodeURIComponent(id)),
        request<CartVariant[]>('/catalog/cart',{method:'POST',body:cart.map((row) => row.variant_id)}),
      ]);
      store = service.data;
      detail = result.data.filter((row) => row.store_id === id);
      lines = cart.filter((row) => detail.some((item) => item.id === row.variant_id));
      if (!lines.length || lines.length > 10 || lines.some((line) => !Number.isInteger(line.quantity) || line.quantity < 1 || line.quantity > 99 || line.quantity > (detail.find((item) => item.id === line.variant_id)?.stock ?? 0))) {
        fatal = true; error = 'Periksa produk dan jumlah di keranjang sebelum melanjutkan.'; return;
      }
      track('checkout_start');
      fulfillment = store.pickup ? 'pickup' : 'delivery';
      if (fulfillment === 'delivery' && store.areas.length === 1) area = store.areas[0].id;
      if (!unknown && (fulfillment === 'pickup' || area)) await review();
    } catch (cause) { fatal = true; error = errorMessage(cause); }
    finally { busy = false; }
  }
  onMount(() => { void initialize(); });

  function input(): QuoteRequest | null {
    if (!store || (fulfillment === 'delivery' && !area)) return null;
    return { store_id:store.id,items:lines,fulfillment,area_id:fulfillment === 'delivery' ? area : null };
  }
  function select() { quote = null; changed = false; previousTotal = null; error = ''; }
  async function review() {
    const selection = input();
    if (!selection) { error = 'Pilih area layanan untuk pengantaran.'; return; }
    busy = true; error = '';
    try { quote = (await request<Quote>('/checkout/quote',{method:'POST',body:selection})).data; }
    catch (cause) { quote = null; error = errorMessage(cause); }
    finally { busy = false; }
  }
  async function submit() {
    if (busy || changed) return;
    if (!quote && !sent) { await review(); return; }
    const selection = input();
    if (!selection) return;
    busy = true; error = '';
    try {
      if (pendingKey && !sent && !allowResubmit) {
        await recover();
        error = 'Pesanan belum ditemukan. Periksa lagi sebelum mengirim ulang pesanan.';
        return;
      }
      if (!sent && quote) sent = {...selection,recipient:{name,phone,address:fulfillment === 'delivery' ? address : null,...(fulfillment === 'delivery' && pin ? {pin} : {})},quote_fingerprint:quote.quote_fingerprint};
      pendingKey ||= crypto.randomUUID();
      sessionStorage.setItem(pendingScope,pendingKey);
      const result = await request<Order>('/orders',{method:'POST',body:sent,key:pendingKey});
      finish(result.data);
    } catch (cause) {
      if (cause instanceof ApiError && [400,401,403,409,422].includes(cause.status)) {
        clearPending();
        const refreshed = cause.problem.fields.quote as Quote | undefined;
        if (cause.status === 409) {
          previousTotal = quote?.total_idr ?? null;
          quote = refreshed ?? null;
          changed = true;
        }
        error = cause.message;
      } else {
        unknown = true;
        error = 'Pesanan belum dapat dipastikan. Periksa status sebelum mencoba lagi.';
      }
    } finally { busy = false; }
  }
  async function check() {
    busy = true; error = '';
    try { await recover(); if (unknown) error = 'Pesanan belum ditemukan. Kamu dapat memeriksa kembali atau mengirim ulang dengan data yang sama.'; }
    catch (cause) { error = errorMessage(cause); }
    finally { busy = false; }
  }
  async function resume() {
    allowResubmit = true;
    unknown = false;
    await review();
  }
  function recheck() {
    changed = false; error = '';
    if (!quote) void review();
  }
</script>
{#if !store && busy}
  <p class="panel" role="status">Memeriksa produk dan layanan toko…</p>
{:else if fatal}
  <div class="notice notice-error" role="alert">{error}{#if pendingKey}<button type="button" class="quiet-link" disabled={busy} onclick={check}>Cek status</button>{/if}</div>
  <a class="quiet-link mt-3" href="/keranjang">Tinjau keranjang</a>
{:else if store}
  <h2 class="shop-line"><Shop size={20}/>{store.name}</h2>
  <form class="checkout-layout grid items-start gap-5 lg:grid-cols-[minmax(0,1fr)_360px]" onsubmit={(event) => {event.preventDefault(); void submit();}}>
    <div class="stack">
      <section class="panel">
        <h2><ShoppingBag/>Produk</h2>
        {#each lines as row (row.variant_id)}
          {@const product = detail.find((item) => item.id === row.variant_id)}
          <div class="list-row">{#if product?.image}<img width="54" height="54" class="rounded-lg object-cover" src={product.image} alt=""/>{/if}<p class="min-w-24 flex-1">{row.quantity} × {product?.name} <span class="muted">{product?.label}</span></p><strong>{money(quote?.items.find((item) => item.variant_id === row.variant_id)?.line_total_idr ?? (product?.price_idr ?? 0)*row.quantity)}</strong></div>
        {/each}
      </section>
      <fieldset class="panel stack" disabled={busy || Boolean(sent)}>
        <h2><MapPin/>Terima pesanan</h2>
        {#if store.pickup}<label class="toggle"><input type="radio" name="fulfillment" value="pickup" bind:group={fulfillment} onchange={select} /> Ambil sendiri di toko · Gratis</label>{/if}
        {#if store.delivery}<label class="toggle"><input type="radio" name="fulfillment" value="delivery" bind:group={fulfillment} onchange={select} /> Antar ke rumah</label>{/if}
        {#if fulfillment === 'delivery'}
          <label class="field">Area layanan<select bind:value={area} required onchange={select}>
            <option value="">Pilih area</option>{#each store.areas as row (row.id)}<option value={row.id}>{row.name} · {money(row.fee_idr ?? 0)}</option>{/each}
          </select></label>
          {#if selectedArea?.road_m}
            <p class="muted">Estimasi rute{selectedArea.via_center ? ' lewat pusat Lambanggelun' : ' toko'} · {(selectedArea.road_m / 1000).toLocaleString('id-ID')} km · {selectedArea.travel_min} menit perjalanan</p>
          {/if}
          <p class="muted">Jika alamat di luar area ini, pilih ambil sendiri bila tersedia.</p>
        {:else if store.pickup_instructions}<p class="muted">{store.pickup_instructions}</p>{/if}
        <label class="field">Nama penerima<input autocomplete="name" minlength="2" maxlength="100" required bind:value={name} /></label>
        <label class="field">Nomor HP<input type="tel" inputmode="tel" autocomplete="tel" pattern={'\\+?[0-9]{8,16}'} required bind:value={phone} /></label>
        {#if fulfillment === 'delivery'}
          <label class="field">Dusun, alamat dan patokan<textarea autocomplete="street-address" minlength="5" maxlength="400" required bind:value={address}></textarea></label>
          <button class="button button-secondary" type="button" aria-expanded={showMap} onclick={() => showMap = !showMap}>Titik pengantaran (opsional)</button>
          {#if showMap}
            {#if selectedArea?.latitude != null && selectedArea.longitude != null}
              {@const {latitude,longitude} = selectedArea}
              <iframe title="Peta referensi desa" class="w-full rounded-lg border" height="220" loading="lazy" referrerpolicy="no-referrer" src={'https://www.openstreetmap.org/export/embed.html?bbox='+[longitude-.025,latitude-.02,longitude+.025,latitude+.02].join(',')+'&layer=mapnik'}></iframe>
            {/if}
            <button class="button button-secondary" type="button" onclick={locate}>Gunakan lokasi perangkat</button>
            <p role="status" class="muted">{locationMessage}</p>
            {#if pin}
              <a class="quiet-link" target="_blank" rel="noreferrer" href={'https://www.google.com/maps?q='+pin.latitude+','+pin.longitude}>Periksa titik di peta</a>
              <button class="quiet-link" type="button" onclick={() => {pin = null; locationMessage = '';}}>Hapus titik</button>
            {/if}
            <label class="field">Atau tempel koordinat (lintang, bujur)
              <input placeholder="-7.12, 109.563" onchange={(event) => {
                const parts = event.currentTarget.value.trim().split(',');
                const [latitude,longitude] = parts.map(Number);
                if (parts.length === 2 && parts.every(part => part.trim()) && Math.abs(latitude) <= 90 && Math.abs(longitude) <= 180) {
                  pin = {latitude,longitude}; locationMessage = 'Titik lokasi ditambahkan.';
                } else { pin = null; locationMessage = 'Masukkan dua angka yang dipisahkan koma.'; }
              }}/>
            </label>
            <p class="muted">Titik membantu kurir menemukan alamat. Ongkir mengikuti area yang dipilih.</p>
          {/if}
        {/if}
      </fieldset>
    </div>
    <section class="panel stack lg:sticky lg:top-4" aria-label="Ringkasan checkout">
      <h2><ReceiptText/>Ringkasan</h2>
      <p class="muted">{fulfillment === 'pickup' ? 'Bayar tunai saat pengambilan' : 'Tunai saat barang diterima (COD)'}</p>
      {#if quote}<dl>
        <div class="list-row"><dt>Subtotal</dt><dd>{money(quote.subtotal_idr)}</dd></div>
        <div class="list-row"><dt>Ongkos antar</dt><dd>{money(quote.delivery_fee_idr)}</dd></div>
        <div class="list-row"><dt class="font-bold">Total</dt><dd class="price text-xl">{money(quote.total_idr)}</dd></div>
      </dl>{/if}
      {#if previousTotal !== null && quote && changed}<p class="notice">Total sebelumnya {money(previousTotal)}. Total sekarang {money(quote.total_idr)}.</p>{/if}
      {#if error}<p class="notice notice-error" role="alert">{error}</p>{/if}
      {#if unknown}
        <button type="button" class="button button-secondary" disabled={busy} onclick={check}>Cek status</button>
        {#if sent}
          <button type="button" class="button" disabled={busy} onclick={submit}>Kirim ulang dengan permintaan yang sama</button>
        {:else}
          <button type="button" class="button" disabled={busy} onclick={resume}>Lanjutkan setelah memeriksa status</button>
        {/if}
      {:else if changed}
        <button type="button" class="button" disabled={busy} onclick={recheck}>Tinjau kembali</button>
      {:else if !quote}
        <button type="button" class="button" disabled={busy} onclick={review}>{busy ? 'Memeriksa…' : 'Periksa total'}</button>
      {:else}
        <button type="submit" class="button" disabled={busy}>{busy ? 'Membuat pesanan…' : 'Buat pesanan · '+money(quote.total_idr)}</button>
        <p class="muted">Pesanan menunggu konfirmasi toko.</p>
      {/if}
    </section>
  </form>
{/if}
