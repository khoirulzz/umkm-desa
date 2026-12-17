<script lang="ts">
  import { Plus } from '@lucide/svelte';
  import type { ProductDetail } from '@pasar-desa/api-client';
  import { request, errorMessage } from '../lib/browser';
  import { addCart } from '../lib/cart';
  let { slug }: { slug:string } = $props();
  let busy = $state(false);
  let message = $state('');
  async function add() {
    busy = true;
    try {
      const product = (await request<ProductDetail>('/catalog/products/' + slug)).data;
      const variant = product.variants.length === 1 ? product.variants[0] : undefined;
      if (!variant) { location.assign('/produk/' + slug); return; }
      message = addCart(variant.id,1,variant.stock) ? 'Masuk keranjang' : 'Jumlah di keranjang mencapai batas stok';
    } catch (error) { message = errorMessage(error); }
    finally { busy = false; }
  }
</script>
<div class="mt-1">
  <button type="button" class="quiet-link" disabled={busy} onclick={add}><Plus size={15} aria-hidden="true"/>{busy ? 'Menambahkan…' : 'Tambah'}</button>
  <p aria-live="polite" class="text-xs leading-snug text-muted">{message}</p>
</div>
