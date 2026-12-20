<script lang="ts">
  import { Bell, Package, Store, MailOpen, ShoppingBag, ChevronRight, RefreshCw } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { request, errorMessage, orderStatus, storeStatus, dateTime } from '../lib/browser';
  let { canReview=false }: {canReview?:boolean} = $props();
  interface Notice {image?:string|null;product_name?:string|null;store_name_snapshot?:string|null;id:string;kind:string;resource_id:string;read_at:string|null;created_at:string}
  let records = $state<Notice[]>([]);
  const filters = [
    {label:'Semua',icon:Bell,match:(_:Notice)=>true},
    {label:'Belum dibaca',icon:MailOpen,match:(n:Notice)=>!n.read_at},
    {label:'Pesanan',icon:Package,match:(n:Notice)=>n.kind.startsWith('order_')},
    {label:'Toko',icon:Store,match:(n:Notice)=>n.kind.startsWith('store_')},
    {label:'Produk',icon:ShoppingBag,match:(n:Notice)=>n.kind.startsWith('product_')},
  ];
  let selected = $state(0);
  const filtered = $derived(records.filter(filters[selected].match));
  const recent = $derived(records.filter((n,i) => n.kind.startsWith('order_') && records.findIndex(r=>r.resource_id===n.resource_id)===i).slice(0,2));
  const updates = $derived(selected===0 ? filtered.filter(n=>!recent.includes(n)) : filtered);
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
    const timer = setInterval(() => {if (!document.hidden && !busy && records.length <= 20) void load();},60_000);
    return () => clearInterval(timer);
  });
</script>
{#if error}<p class="notice notice-error" role="alert">{error}</p>{/if}
{#if recent.length && selected===0}
  <section class="inbox-block">
    <div class="group-top"><h2>Status pesanan</h2><a href="/akun/pesanan">Lihat semua <ChevronRight size={15}/></a></div>
    {#each recent as row (row.id)}
      <button type="button" class="notice-feature" onclick={() => open(row)}>
        <span><strong>{label(row.kind)}{#if !row.read_at}<i aria-label="Belum dibaca"></i>{/if}</strong>
          <span>{row.product_name ?? 'Lihat detail pesanan'}</span>
          {#if row.store_name_snapshot}<em>{row.store_name_snapshot}</em>{/if}
          <time datetime={row.created_at}>{dateTime(row.created_at)}</time>
        </span>
        {#if row.image}<img src={row.image} alt="" width="68" height="68" />{:else}<Package size={30} />{/if}
      </button>
    {/each}
  </section>
{/if}
<section class="inbox-block">
  <div class="group-top"><h2>Kabar terbaru</h2>
    <button type="button" disabled={busy} onclick={() => load()}><RefreshCw size={14} />{busy ? 'Memuat…' : 'Muat ulang'}</button>
  </div>
  <div class="shortcuts inbox-tabs" role="group" aria-label="Jenis notifikasi">
    {#each filters as f,i}
      {@const Icon=f.icon}
      <button aria-pressed={selected===i} onclick={()=>selected=i}><Icon size={21}/>{f.label}</button>
    {/each}
  </div>
  {#each updates as row (row.id)}
    <button type="button" class="notice-line" onclick={()=>open(row)}>
      <span class="stamp">{#if row.kind.startsWith('store_')}<Store/>{:else if row.kind.startsWith('order_')}<Package/>{:else}<ShoppingBag/>{/if}</span>
      <span><strong>{label(row.kind)}{#if !row.read_at}<i aria-label="Belum dibaca"></i>{/if}</strong>
        {#if row.product_name}<span>{row.product_name}</span>{/if}
        <time datetime={row.created_at}>{dateTime(row.created_at)}</time>
      </span>
      <ChevronRight size={16}/>
    </button>
  {:else}
    {#if !busy && !error}<p class="empty-line"><MailOpen size={30}/>{next ? 'Tidak ada yang cocok di halaman ini.' : recent.length ? 'Tidak ada kabar lainnya.' : 'Belum ada notifikasi.'}</p>{/if}
  {/each}
  {#if next}<button type="button" class="quiet-link" onclick={() => load(true)} disabled={busy}>Muat lebih banyak</button>{/if}
</section>
