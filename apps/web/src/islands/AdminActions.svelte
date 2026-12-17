<script lang="ts">
  import { untrack } from 'svelte';
  import { request, errorMessage } from '../lib/browser';
  type RecordEntry = {id:string;name?:string;status?:string;version?:number;active?:number;sort_order?:number;target_type?:string;target_id?:string;resolution?:string};
  let { section, entry=null }: {section:string;entry?:RecordEntry|null} = $props();
  let action = $state('');
  let reason = $state('');
  let name = $state(untrack(() => entry?.name ?? ''));
  let active = $state(untrack(() => entry?.active !== 0));
  let sort = $state(untrack(() => entry?.sort_order ?? 0));
  let editing = $state(untrack(() => !entry));
  let busy = $state(false);
  let error = $state('');
  let dialog = $state<HTMLDialogElement>();
  let order = $state<{order_number:string;status:string;version:number}|null>(null);
  let prior:HTMLButtonElement | undefined;
  let reference = $derived(section === 'kategori' || section === 'wilayah');
  let options = $derived(section === 'produk' ? entry?.status === 'blocked' ? [['unblock','Buka blokir ke draf']]
    : entry?.status === 'published' ? [['block','Blokir produk']] : []
    : section === 'laporan' ? entry?.status === 'resolved' ? [] : [['reviewing','Tinjau'],['resolved','Selesaikan laporan']]
    : entry?.status === 'pending' ? [['approve','Setujui'],['reject','Kembalikan pengajuan']]
    : entry?.status === 'active' ? [['suspend','Tangguhkan']] : entry?.status === 'suspended' ? [['reinstate','Aktifkan kembali']] : []);
  async function confirm(id:string,event:MouseEvent) {
    action=id; reason=''; error='';
    prior = event.currentTarget as HTMLButtonElement;
    dialog?.showModal();
    if (id === 'cancel_order' && entry?.target_id) {
      order = null; busy = true;
      try { order = (await request<{order_number:string;status:string;version:number}>('/admin/orders/'+entry.target_id+'/context')).data; }
      catch (cause) { error = errorMessage(cause); }
      finally { busy = false; }
    }
  }
  async function save() {
    busy=true;error='';
    try {
      if (reference) {
        const path=section==='kategori' ? '/admin/categories' : '/admin/areas';
        await request(path+(entry ? '/'+entry.id : ''),{method:entry ? 'PATCH' : 'POST',
          body:{name,active,sort_order:sort}});
        location.reload();return;
      }
      if (!entry) return;
      if (action === 'cancel_order') {
        if (!order) return;
        await request('/admin/orders/'+entry.target_id+'/cancel',{method:'POST',body:{reason,version:order.version}});
      } else if (section==='laporan') {
        await request('/admin/reports/'+entry.id,{method:'PATCH',body:{status:action,resolution:reason}});
      } else {
        const path=section==='produk' ? '/admin/products/'+entry.id+'/moderate' : '/admin/stores/'+entry.id+'/decision';
        await request(path,{method:'POST',body:{action,reason,version:entry.version}});
      }
      location.reload();
    } catch (cause) { error=errorMessage(cause); }
    finally {busy=false;}
  }
</script>
{#if reference}
  {#if editing}
    <form class="stack w-full" onsubmit={(event) => {event.preventDefault();void save();}}>
      <label class="field">Nama<input required minlength="2" maxlength="100" bind:value={name} /></label>
      {#if section==='kategori'}<label class="field">Urutan tampilan<input required type="number" min="0" max="10000" bind:value={sort} /></label>{/if}
      <label class="toggle"><input type="checkbox" bind:checked={active} /> Aktif</label>
      {#if !active}<p class="muted">{section==='wilayah' ? 'Area tidak dapat digunakan untuk checkout baru.' : 'Kategori tidak muncul dalam navigasi. Tautan produk tetap tersedia.'}</p>{/if}
      <div class="form-actions"><button class="button" type="submit" disabled={busy}>{entry ? 'Simpan' : 'Tambah'}</button>
        {#if entry}<button class="button button-secondary" type="button" onclick={() => editing=false}>Batal</button>{/if}</div>
      {#if error}<p class="notice notice-error" role="alert">{error}</p>{/if}
    </form>
  {:else}<button class="quiet-link" type="button" onclick={() => editing=true}>Edit</button>{/if}
{:else if entry}
  <div class="form-actions">
    {#each options as [id,label] (id)}<button class="button button-secondary" type="button" onclick={(event) => confirm(id,event)}>{label}</button>{/each}
    {#if section === 'laporan' && entry.target_type === 'order' && entry.target_id && entry.status !== 'resolved'}
      <button class="quiet-link" type="button" onclick={(event) => confirm('cancel_order',event)}>Batalkan pesanan terkait</button>
    {/if}
  </div>
  <dialog bind:this={dialog} class="panel m-auto w-[min(92vw,520px)] backdrop:bg-black/40" aria-labelledby={'admin-action-'+entry.id} onclose={() => prior?.focus()}>
    <form class="stack" onsubmit={(event) => {event.preventDefault();void save();}}>
      <h2 id={'admin-action-'+entry.id}>{action === 'cancel_order' ? 'Batalkan pesanan terkait' : options.find(([id]) => id===action)?.[1]}{entry.name ? ' · '+entry.name : ''}</h2>
      {#if action==='suspend'}<p class="muted">Toko tidak muncul di katalog dan tidak menerima pesanan baru. Pesanan berjalan masih dapat diproses.</p>{/if}
      {#if action==='unblock'}<p class="muted">Produk kembali menjadi draf dan perlu diterbitkan oleh penjual.</p>{/if}
      {#if action==='cancel_order'}<p class="muted text-wrap">{order ? order.order_number : 'Memeriksa pesanan…'}</p>{#if order && !['accepted','preparing'].includes(order.status)}<p class="notice">Status saat ini tidak memungkinkan pembatalan pengelola.</p>{/if}{/if}
      <label class="field">{section==='laporan' && action!=='cancel_order' ? 'Catatan penanganan' : 'Alasan'}<textarea required={action !== 'approve' && action !== 'reinstate'} maxlength={section === 'laporan' && action !== 'cancel_order' ? 600 : 300} bind:value={reason}></textarea></label>
      {#if error}<p class="notice notice-error" role="alert">{error}</p>{/if}
      <div class="form-actions"><button type="button" class="button button-secondary" onclick={() => dialog?.close()}>Kembali</button><button type="submit" class="button" disabled={busy || (action==='cancel_order' && (!order || !['accepted','preparing'].includes(order.status)))}>{busy ? 'Menyimpan…' : 'Konfirmasi'}</button></div>
    </form>
  </dialog>
{/if}
