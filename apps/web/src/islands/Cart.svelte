<script lang="ts">
  import { onMount } from 'svelte';
  import { ShoppingBag, Package, ArrowRight } from '@lucide/svelte';
  import type { CartLine, CartVariant } from '@pasar-desa/api-client';
  import { readCart, writeCart } from '../lib/cart';
  import { request, money, errorMessage } from '../lib/browser';
  let items = $state<CartLine[]>([]);
  let details = $state<CartVariant[]>([]);
  let busy = $state(true);
  let message = $state('');
  const groups = $derived(details.filter((row) => items.some((item) => item.variant_id === row.id)).reduce((result,row) => {
    (result[row.store_id] ??= []).push(row); return result;
  }, {} as Record<string,CartVariant[]>));
  const missing = $derived(items.filter((item) => !details.some((row) => row.id === item.variant_id)));
  const quantity = (id: string) => items.find((row) => row.variant_id === id)?.quantity ?? 0;
  async function reload() {
    items = readCart();
    busy = true;
    message = '';
    try { details = items.length ? (await request<CartVariant[]>('/catalog/cart',{method:'POST',body:items.map((row) => row.variant_id)})).data : []; }
    catch (error) { message = errorMessage(error); }
    finally { busy = false; }
  }
  onMount(() => { void reload(); });
  function change(id: string, value: number) {
    try {
      const next = readCart().filter((item) => item.variant_id !== id);
      if (value > 0) next.push({variant_id:id,quantity:value});
      writeCart(next);
      items = next;
    } catch { message = 'Keranjang belum bisa disimpan di perangkat ini.'; }
  }
</script>
{#if busy}
  <p class="panel" role="status">Memeriksa keranjang…</p>
{:else if message}
  <div class="notice notice-error" role="alert">{message} <button class="quiet-link" type="button" onclick={reload}>Coba lagi</button></div>
{:else if !items.length}
  <section class="panel max-w-xl"><ShoppingBag size={29} class="mb-3 text-primary" aria-hidden="true" /><h2>Keranjangmu masih kosong</h2><a class="button mt-4" href="/produk">Cari produk <ArrowRight size={16} aria-hidden="true" /></a></section>
{:else}
  <p class="muted mb-4">Pesan dari satu toko setiap kali checkout. Stok dapat berubah sebelum pesanan dibuat.</p>
  <div class="stack max-w-3xl">
    {#each Object.entries(groups) as [storeId,rows] (storeId)}
      <section class="panel">
        <h2>{rows[0].store_name}</h2>
        {#each rows as row (row.id)}
          <div class="list-row">
            <div class="flex min-w-0 items-center gap-3">
              <div class="grid size-12 shrink-0 place-items-center overflow-hidden rounded bg-surface-subtle">
                {#if row.image}<img class="size-full object-cover" src={row.image} alt="" />{:else}<Package size={23} class="placeholder-icon" aria-hidden="true" />{/if}
              </div>
              <div class="min-w-0">
                <a class="text-wrap font-bold hover:underline" href={'/produk/'+row.slug}>{row.name}</a>
                <p class="muted">{row.label} · {money(row.price_idr)}</p>
                {#if row.stock < quantity(row.id)}<p class="text-sm font-semibold text-danger">{row.stock ? `Stok tersisa ${row.stock}` : 'Stok sedang habis'}</p>{/if}
              </div>
            </div>
            <div class="flex items-end gap-2">
              <label class="field">Jumlah
                <input class="max-w-[74px]" type="number" min="1" max={Math.min(row.stock,99)} value={quantity(row.id)} disabled={!row.stock} onchange={(event) => {const value = event.currentTarget.valueAsNumber; if (Number.isInteger(value) && value >= 1 && value <= Math.min(row.stock,99)) change(row.id,value); else event.currentTarget.value = String(quantity(row.id));}} />
              </label>
              <button class="quiet-link" type="button" onclick={() => change(row.id,0)} aria-label={'Hapus '+row.name+' '+row.label}>Hapus</button>
            </div>
          </div>
        {/each}
        <div class="mt-3 flex flex-wrap items-center justify-between gap-3">
          <p class="font-semibold">Subtotal <span class="price ml-2">{money(rows.reduce((sum,row) => sum+row.price_idr*quantity(row.id),0))}</span></p>
          {#if rows.length <= 10 && rows.every((row) => row.stock >= quantity(row.id))}
            <a class="button" href={'/checkout?toko='+encodeURIComponent(storeId)}>Checkout toko ini</a>
          {:else}<p class="muted">Periksa stok dan batasi hingga 10 varian untuk satu pesanan.</p>{/if}
        </div>
      </section>
    {/each}
    {#if missing.length}
      <section class="panel"><h2>Produk tidak tersedia</h2>
        {#each missing as entry,index (entry.variant_id)}
          <div class="list-row"><p>Barang {index+1} · {entry.quantity} unit</p><button class="quiet-link" type="button" onclick={() => change(entry.variant_id,0)}>Hapus</button></div>
        {/each}
      </section>
    {/if}
  </div>
{/if}
