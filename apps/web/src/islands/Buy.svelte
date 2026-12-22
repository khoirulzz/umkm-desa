<script lang="ts">
  import { Package, Share2, Minus, Plus, ShoppingBag } from '@lucide/svelte';
  import type { ProductDetail } from '@pasar-desa/api-client';
  import { onMount, type Snippet } from 'svelte';
  import { addCart } from '../lib/cart';
  import { money } from '../lib/browser';
  let { item, canonical, children }: { item:ProductDetail;canonical:string;children?:Snippet } = $props();
  let ready = $state(false);
  onMount(() => {
    ready = true;
    try {
      const recent: string[] = JSON.parse(sessionStorage.getItem('pasar.recent') ?? '[]');
      sessionStorage.setItem('pasar.recent',JSON.stringify([...new Set([item.slug,...recent])].slice(0,4)));
    } catch { /* Shopping still works without session storage. */ }
  });
  let selected = $state('');
  const variant = $derived(item.variants.find((option) => option.id === selected) ?? item.variants.find((option) => option.stock > 0) ?? item.variants[0]);
  let quantity = $state(1);
  let photo = $state(0);
  let message = $state('');
  let added = $state(false);
  const max = $derived(Math.min(99,variant?.stock ?? 0));
  async function share() {
    try {
      if (navigator.share) await navigator.share({title:item.name,url:canonical});
      else { await navigator.clipboard.writeText(canonical); message = 'Tautan produk disalin.'; }
    } catch (error) {
      if (!(error instanceof DOMException && error.name === 'AbortError')) message = 'Tautan belum berhasil disalin.';
    }
  }
  function add(go = false) {
    if (!ready || !variant || !max) return;
    try {
      if (go) {
        location.assign('/checkout?toko='+encodeURIComponent(item.store_id)+'&varian='+encodeURIComponent(variant.id)+'&jumlah='+quantity);
        return;
      }
      added = addCart(variant.id,quantity,variant.stock);
      message = added ? 'Produk ditambahkan ke keranjang.' : 'Jumlah di keranjang mencapai batas stok.';
    } catch { message = 'Keranjang belum bisa disimpan di perangkat ini.'; }
  }
</script>
<div class="purchase grid min-w-0 gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)] lg:gap-10">
  <div class="min-w-0">
    <div class="product-photo rounded-xl border border-border">
      {#if item.images[photo]}
        <img src={item.images[photo].url} alt={item.images[photo].alt || item.name} width="640" height="640" fetchpriority="high" />
      {:else}
        <Package size={58} strokeWidth={1.3} class="placeholder-icon" aria-hidden="true" />
      {/if}
    </div>
    {#if item.images.length > 1}
      <div class="mt-3 flex flex-wrap gap-2" aria-label="Galeri foto">
        {#each item.images as image,index (image.url)}
          <button type="button" class="size-14 overflow-hidden rounded-md border border-control-border aria-pressed:ring-2 aria-pressed:ring-primary" aria-label={'Lihat foto '+(index+1)} aria-pressed={photo === index} disabled={!ready} onclick={() => photo = index}>
            <img class="size-full object-cover" src={image.url} alt="" loading="lazy" />
          </button>
        {/each}
      </div>
    {/if}
  </div>
  <div class="purchase-info stack content-start">
    <div>
      <div class="flex items-start justify-between gap-2"><h1 class="text-wrap">{item.name}</h1><button class="icon-button shrink-0" type="button" aria-label="Bagikan produk" disabled={!ready} onclick={share}><Share2 size={20} aria-hidden="true" /></button></div>
      <p class="price mt-2 text-[28px] md:text-[32px]">{money(variant?.price_idr ?? item.price_idr)}</p>
      <p class="chip mt-2" aria-live="polite">{variant?.stock ? 'Stok tersedia' : 'Stok sedang habis'}</p>
    </div>
    {#if item.variants.length > 1}
      <label class="field">Varian<select value={variant?.id} disabled={!ready} onchange={(event) => { selected = event.currentTarget.value; quantity = 1; }}>
        {#each item.variants as option (option.id)}<option value={option.id}>{option.label}{option.stock ? '' : ' (habis)'}</option>{/each}
      </select></label>
    {/if}
    <div class="flex items-center gap-2">
      <span class="text-sm font-bold">Jumlah</span>
      <button class="icon-button border border-control-border" type="button" aria-label="Kurangi jumlah" disabled={!ready || quantity <= 1 || !max} onclick={() => quantity--}><Minus size={17} aria-hidden="true"/></button>
      <output class="min-w-8 text-center">{quantity}</output>
      <button class="icon-button border border-control-border" type="button" aria-label="Tambah jumlah" disabled={!ready || quantity >= max} onclick={() => quantity++}><Plus size={17} aria-hidden="true"/></button>
    </div>
    <div class="sticky-actions">
      {#if !ready}<p class="muted mb-2" role="status">Menyiapkan pilihan produk…</p>{/if}
      <div class="form-actions">
        <button class="button button-secondary" type="button" disabled={!ready || !max} onclick={() => add()}><ShoppingBag size={17} aria-hidden="true"/> Tambah ke keranjang</button>
        <button class="button" type="button" disabled={!ready || !max} onclick={() => add(true)}>Beli sekarang</button>
        {#if item.store.public_contact}
          <a class="quiet-link" href={'https://wa.me/'+item.store.public_contact.replace(/^0/,'62').replace(/^\+/,'')}>Hubungi penjual</a>
        {/if}
      </div>
      <p class="muted mt-1" aria-live="polite">{message}</p>
      {#if added}<a class="quiet-link" href="/keranjang">Lihat keranjang</a>{/if}
    </div>
    {@render children?.()}
  </div>
</div>
