<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { Package, Plus, X, Store, Check, ChevronDown } from '@lucide/svelte';
  import type { Product, ProductDetail, Variant } from '@pasar-desa/api-client';
  import { money, request, errorMessage } from '../lib/browser';
  import { addCart } from '../lib/cart';

  let { items, cursor = null, priority = false }: {
    items: Product[]; cursor?: string | null; priority?: boolean
  } = $props();
  let extra = $state<Product[]>([]);
  let next = $state<string | null | undefined>(undefined);
  const after = $derived(next === undefined ? cursor : next);
  const products = $derived([...items, ...extra]);
  let loading = $state(false);
  let loadError = $state('');
  let busy = $state('');
  let added = $state('');
  let message = $state('');
  let dialog: HTMLDialogElement;
  let detail = $state<ProductDetail>();
  let timer: ReturnType<typeof setTimeout>;
  let ready = $state(false);
  onMount(() => {
    ready = true;
    // Keep additional batches on Back without persisting a catalog across sessions.
    if (cursor) {
      const saved = history.state?.marketFeed;
      const navigation = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming;
      if (navigation?.type === 'back_forward' && saved?.cursor === cursor && saved?.time > Date.now()-300000) {
        extra = saved.extra;
        next = saved.next;
        void tick().then(() => window.scrollTo(0,saved.y));
      }
    }
    function save() {
      if (!cursor || !extra.length || extra.length > 200) return;
      try {
        history.replaceState({...history.state,marketFeed:{
          cursor, extra:$state.snapshot(extra), next, y:window.scrollY, time:Date.now()
        }},'');
      } catch { /* Native history remains available if the browser has a small quota. */ }
    }
    window.addEventListener('pagehide',save);
    return () => { clearTimeout(timer); window.removeEventListener('pagehide',save); };
  });

  async function more() {
    if (!after || loading) return;
    loading = true;
    loadError = '';
    try {
      const result = await request<Product[]>('/catalog/products?sort=discovery&limit=20&cursor='+encodeURIComponent(after));
      const seen = new Set(products.map(item => item.id));
      const fresh = result.data.filter(item => !seen.has(item.id));
      extra.push(...fresh);
      next = result.page?.next_cursor ?? null;
      await tick();
      if (fresh.length) document.querySelector<HTMLAnchorElement>('[data-product="'+CSS.escape(fresh[0].id)+'"]')?.focus({preventScroll:true});
    } catch (error) { loadError = errorMessage(error); }
    finally { loading = false; }
  }

  function notify(text: string, id = '') {
    clearTimeout(timer);
    added = id;
    message = text;
    timer = setTimeout(() => { message = ''; added = ''; }, 3200);
  }
  function add(product: ProductDetail, variant: Variant) {
    dialog.close();
    try {
      if (addCart(variant.id,1,variant.stock)) notify(product.name+' masuk keranjang',product.id);
      else notify('Batas stok atau kapasitas keranjang tercapai.');
    } catch { notify('Keranjang belum bisa disimpan di perangkat ini.'); }
  }
  async function choose(item: Product) {
    if (busy) return;
    busy = item.id;
    try {
      const product = (await request<ProductDetail>('/catalog/products/'+encodeURIComponent(item.slug))).data;
      if (!product.variants.some(v => v.stock > 0)) { notify('Stok produk sudah habis.'); return; }
      if (product.variants.length === 1) add(product,product.variants[0]);
      else {
        detail = product;
        await tick();
        dialog.showModal();
      }
    } catch (error) { notify(errorMessage(error)); }
    finally { busy = ''; }
  }
</script>
<div class="product-grid">
  {#each products as item,index (item.id)}
    <article class="product-card">
      <a class="product-photo" href={'/produk/'+item.slug} tabindex="-1" aria-hidden="true">
        {#if item.image}
          <img src={item.image} alt={item.image_alt || item.name} width="480" height="480" loading={priority && index < 2 ? 'eager' : 'lazy'} decoding="async" />
        {:else}
          <Package size={38} strokeWidth={1.35} class="placeholder-icon" />
        {/if}
        {#if !item.stock}<span class="sold">Stok habis</span>{/if}
      </a>
      <div class="card-copy">
        <h3><a data-product={item.id} class="line-clamp-2 hover:underline" href={'/produk/'+item.slug}>{item.name}</a></h3>
        <p class="price">{#if item.max_price_idr > item.price_idr}<small>Mulai </small>{/if}{money(item.price_idr)}</p>
        <div class="merchant">
          <a href={'/toko/'+item.store_slug}><Store size={13} aria-hidden="true" /><span class="truncate">{item.store_name}</span></a>
          {#if item.stock > 0}
            <button type="button" class="quick" disabled={!ready || !!busy} aria-label={(item.variant_count > 1 ? 'Pilih varian ' : 'Tambah ')+item.name} onclick={() => choose(item)}>
              {#if busy === item.id}…{:else if added === item.id}<Check size={18} />{:else}<Plus size={19} />{/if}
            </button>
          {/if}
        </div>
      </div>
    </article>
  {/each}
</div>
{#if after}
  <div class="mt-5 text-center">
    {#if loadError}<p role="alert" class="mb-2 text-sm text-danger">{loadError}</p>{/if}
    <button class="button button-secondary" disabled={loading || !ready} onclick={more}>{loading ? 'Memuat…' : 'Muat lebih banyak'} <ChevronDown size={16}/></button>
  </div>
{/if}
<div role="status" class:toast={!!message}>{message}</div>
<dialog bind:this={dialog} aria-label="Pilih varian" class="variants">
  {#if detail}
    {@const product = detail}
    <div class="mb-3 flex items-center justify-between gap-4">
      <div><p class="muted">Pilih varian</p><h2 class="text-lg!">{product.name}</h2></div>
      <button aria-label="Tutup" class="icon-button" onclick={() => dialog.close()}><X size={20}/></button>
    </div>
    {#each product.variants as variant (variant.id)}
      <button class="option" disabled={!variant.stock} onclick={() => add(product,variant)}>
        <span>{variant.label}</span><strong>{variant.stock ? money(variant.price_idr) : 'Habis'}</strong><Plus size={16}/>
      </button>
    {/each}
    <a class="quiet-link mt-2" href={'/produk/'+product.slug}>Lihat detail produk</a>
  {/if}
</dialog>
