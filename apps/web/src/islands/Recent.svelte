<script lang="ts">
  import { onMount } from 'svelte';
  import type { ProductDetail } from '@pasar-desa/api-client';
  import { request } from '../lib/browser';
  import ProductGrid from './ProductGrid.svelte';
  let items = $state<ProductDetail[]>([]);
  onMount(() => {
    try {
      const slugs: string[] = JSON.parse(sessionStorage.getItem('pasar.recent') ?? '[]');
      const valid = slugs.filter(slug => typeof slug === 'string' && /^[a-z0-9_-]{1,80}$/i.test(slug)).slice(0,4);
      // Revalidate visibility and current prices before displaying previously seen products.
      void Promise.allSettled(valid.map(slug => request<ProductDetail>('/catalog/products/'+slug)))
        .then(results => { items = results.flatMap(r => r.status === 'fulfilled' ? [r.value.data] : []); });
    } catch { /* Browsers can disable storage. */ }
  });
  function clear() {
    items = [];
    try { sessionStorage.removeItem('pasar.recent'); } catch { /* Storage disabled. */ }
  }
</script>
<div class="min-h-px">
{#if items.length}
  <section class="mt-7">
    <div class="section-heading"><h2>Terakhir dilihat</h2><button class="quiet-link" onclick={clear}>Hapus riwayat</button></div>
    <ProductGrid {items} />
  </section>
{/if}
</div>
