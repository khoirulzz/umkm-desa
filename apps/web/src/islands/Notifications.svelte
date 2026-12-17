<script lang="ts">
  import { onMount } from 'svelte';
  import { request, errorMessage, orderStatus, storeStatus, dateTime } from '../lib/browser';
  let { canReview=false }: {canReview?:boolean} = $props();
  interface Notice {id:string;kind:string;resource_id:string;read_at:string|null;created_at:string}
  let records = $state<Notice[]>([]);
  let next = $state<string | null>(null);
  let error = $state('');
  let busy = $state(true);
  async function load(append = false) {
    busy = true; error = '';
    try {
      const suffix = append && next ? '?cursor='+encodeURIComponent(next) : '';
      const result = await request<Notice[]>('/notifications'+suffix);
      records = append ? [...records,...result.data] : result.data;
      next = result.page?.next_cursor ?? null;
    } catch (cause) { error = errorMessage(cause); }
    finally { busy = false; }
  }
  async function open(row:Notice) {
    try {
      await request('/notifications/'+encodeURIComponent(row.id)+'/read',{method:'POST'});
      if (row.kind === 'order_new' || row.kind.startsWith('order_seller_')) location.assign('/jual/pesanan/'+row.resource_id);
      else if (row.kind.startsWith('order_')) location.assign('/akun/pesanan/'+row.resource_id);
      else if (row.kind === 'store_application' && canReview) location.assign('/admin/verifikasi');
      else if (row.kind.startsWith('product_')) location.assign('/jual/produk/'+row.resource_id);
      else location.assign('/akun/pengajuan-toko');
    } catch (cause) { error = errorMessage(cause); }
  }
  function label(kind:string) {
    if (kind === 'order_new') return 'Pesanan baru';
    if (kind === 'store_application') return 'Pengajuan toko baru';
    if (kind.startsWith('product_')) return 'Status moderasi produk berubah';
    if (kind.startsWith('store_')) return storeStatus[kind.slice(6)] ?? 'Status toko berubah';
    return orderStatus[kind.replace(/^order_(seller_)?/,'')] ?? 'Status pesanan berubah';
  }
  onMount(() => {
    void load();
    const timer = setInterval(() => {if (!document.hidden && !busy) void load();},60_000);
    return () => clearInterval(timer);
  });
</script>
<div class="panel">
  <button type="button" class="quiet-link" disabled={busy} onclick={() => load()}>{busy ? 'Memuat…' : 'Muat ulang'}</button>
  {#if error}<p class="notice notice-error" role="alert">{error}</p>{/if}
  {#if !records.length && !busy && !error}<p class="muted">Belum ada notifikasi.</p>{/if}
  {#each records as row (row.id)}
    <div class="list-row"><div><p class="font-bold">{label(row.kind)}</p><time class="muted" datetime={row.created_at}>{dateTime(row.created_at)}</time>{#if !row.read_at}<span class="chip ml-2">Belum dibaca</span>{/if}</div><button type="button" class="quiet-link" onclick={() => open(row)}>Buka</button></div>
  {/each}
  {#if next}<button type="button" class="button button-secondary mt-3" onclick={() => load(true)} disabled={busy}>Berikutnya</button>{/if}
</div>
