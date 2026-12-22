<script lang="ts">
  import { untrack } from 'svelte';
  import { Check, CircleQuestionMark, Copy } from '@lucide/svelte';
  import type { Order } from '@pasar-desa/api-client';
  import { dateTime, errorMessage, money, orderStatus, paymentStatus, request } from '../lib/browser';
  let { initial, seller=false }: {initial:Order;seller?:boolean} = $props();
  let order = $state(untrack(() => initial));
  let busy = $state(false);
  let message = $state('');
  let failed = $state(false);
  let action = $state('');
  let reason = $state('');
  let confirmed = $state(false);
  let dialog = $state<HTMLDialogElement>();
  let trigger: HTMLButtonElement | undefined;
  const primary = $derived(!seller ? (order.status === 'pending' ? ['cancel','Batalkan pesanan'] : null)
    : order.status === 'pending' && order.store_status === 'active' && Date.parse(order.confirm_by) > Date.now() ? ['accept','Terima pesanan']
    : order.status === 'accepted' ? ['prepare','Mulai siapkan']
    : order.status === 'preparing' ? order.fulfillment === 'pickup' ? ['ready','Siap diambil'] : ['dispatch','Mulai antar']
    : ['ready_for_pickup','out_for_delivery'].includes(order.status) ? ['complete','Selesaikan pesanan'] : null);
  const exception = $derived(seller && (order.status === 'pending' ? ['reject','Tolak pesanan']
    : ['accepted','preparing'].includes(order.status) ? ['cancel','Batalkan pesanan'] : null));
  function prompt(value: string,event: MouseEvent) {
    trigger = event.currentTarget as HTMLButtonElement;
    action = value; reason = ''; confirmed = false;
    dialog?.showModal();
  }
  async function transition() {
    busy = true; message = ''; failed = false;
    try {
      const path = seller ? '/seller/orders/'+order.id+'/transition' : '/orders/'+order.id+'/cancel';
      order = (await request<Order>(path,{method:'POST',body:{action,reason,confirmed,version:order.version}})).data;
      dialog?.close();
      message = 'Status pesanan diperbarui.';
    } catch (error) { failed = true; message = errorMessage(error); dialog?.close(); }
    finally { busy = false; }
  }
  async function copy() {
    try { await navigator.clipboard.writeText(order.order_number); failed = false; message = 'Nomor pesanan disalin.'; }
    catch { failed = true; message = 'Nomor pesanan belum bisa disalin.'; }
  }
</script>
<div class="stack">
  <section class="panel order-head">
    <p class="chip">{orderStatus[order.status]}</p>
    <h2 class="mt-2">{order.store_name_snapshot}</h2>
    <p class="muted">{dateTime(order.created_at)}</p>
    <p class="flex flex-wrap items-center gap-2"><span class="text-wrap font-semibold">{order.order_number}</span><button type="button" class="icon-button" aria-label="Salin nomor pesanan" onclick={copy}><Copy size={17} aria-hidden="true" /></button></p>
    {#if order.status === 'pending'}<p class="muted">Batas konfirmasi {dateTime(order.confirm_by)}</p>{/if}
    {#if order.transition_reason}<p class="notice mt-2">{order.transition_reason}</p>{/if}
    <div class="form-actions mt-3">
      {#if primary}<button class="button" type="button" onclick={(event) => prompt(primary![0],event)}>{primary[1]}</button>{/if}
      {#if exception}<button class="button button-secondary" type="button" onclick={(event) => prompt(exception![0],event)}>{exception[1]}</button>{/if}
      <a class="quiet-link" href={'/bantuan?jenis=order&target='+encodeURIComponent(order.id)}><CircleQuestionMark size={16} aria-hidden="true" /> Bantuan pesanan</a>
    </div>
    {#if message}<p class="notice mt-3" class:notice-error={failed} role={failed ? 'alert' : 'status'}>{message}{#if failed} <a class="quiet-link" href={seller ? '/jual/pesanan/'+order.id : '/akun/pesanan/'+order.id}>Muat ulang</a>{/if}</p>{/if}
  </section>
  <div class="grid gap-4 lg:grid-cols-2">
    <section class="panel"><h2>Barang dan pembayaran</h2>
      {#each order.items as row (row.variant_id)}<div class="list-row"><p>{row.quantity} × {row.product_name_snapshot} <span class="muted">· {row.variant_label_snapshot}</span></p><span>{money(row.line_total_idr)}</span></div>{/each}
      <div class="list-row"><span>Subtotal</span><span>{money(order.subtotal_idr)}</span></div>
      <div class="list-row"><span>Ongkos antar</span><span>{money(order.delivery_fee_idr)}</span></div>
      <div class="list-row"><strong>Total</strong><strong class="price">{money(order.total_idr)}</strong></div>
      <p class="chip mt-2">{paymentStatus[order.payment_status]}</p>
    </section>
    <section class="panel"><h2>{order.fulfillment === 'pickup' ? 'Ambil sendiri' : 'Antar ke rumah'}</h2>
      <p class="mt-2">{order.recipient_name} · {order.recipient_phone}</p>
      {#if order.delivery_latitude != null && order.delivery_longitude != null}
        <a class="quiet-link" target="_blank" rel="noreferrer" href={'https://www.google.com/maps?q='+order.delivery_latitude+','+order.delivery_longitude}>Buka titik pengantaran di peta</a>
      {/if}
      {#if order.address_snapshot}<p class="text-wrap whitespace-pre-line text-sm">{order.address_snapshot}</p>{/if}
      {#if order.area_name_snapshot}<p class="muted">{order.area_name_snapshot}</p>{/if}
      {#if order.pickup_instructions_snapshot}<p class="muted">{order.pickup_instructions_snapshot}</p>{/if}
    </section>
  </div>
  <section class="panel"><h2>Riwayat status</h2><ol class="timeline">
    {#each order.events as event,index (index)}
      <li class="list-row"><div class="flex items-start gap-2"><Check size={17} class="mt-1 text-primary" aria-hidden="true" /><div><strong>{orderStatus[event.to_status]}</strong>{#if event.reason}<p class="muted">{event.reason}</p>{/if}</div></div><time class="muted" datetime={event.created_at}>{dateTime(event.created_at)}</time></li>
    {/each}
  </ol></section>
</div>
<dialog bind:this={dialog} aria-labelledby="konfirmasi-pesanan" class="panel m-auto w-[min(90vw,520px)] backdrop:bg-black/40" onclose={() => trigger?.focus()}>
  <form class="stack" onsubmit={(event) => {event.preventDefault(); void transition();}}>
    <h2 id="konfirmasi-pesanan">{action === 'cancel' ? 'Batalkan pesanan?' : action === 'reject' ? 'Tolak pesanan?' : action === 'complete' ? 'Selesaikan pesanan?' : 'Perbarui status pesanan?'}</h2>
    {#if ['cancel','reject'].includes(action)}<p class="muted">Stok barang akan dikembalikan ke toko.</p>{/if}
    {#if seller && ['reject','cancel'].includes(action)}<label class="field">Alasan<textarea required maxlength="300" bind:value={reason}></textarea></label>{/if}
    {#if action === 'complete'}<label class="toggle"><input type="checkbox" required bind:checked={confirmed} /> Barang sudah diserahkan dan pembayaran tunai sudah diterima.</label>{/if}
    <div class="form-actions"><button class="button button-secondary" type="button" onclick={() => dialog?.close()}>Kembali</button><button class="button" type="submit" disabled={busy}>{busy ? 'Menyimpan…' : 'Konfirmasi'}</button></div>
  </form>
</dialog>
