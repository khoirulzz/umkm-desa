<script lang="ts">
  import { untrack } from 'svelte';
  import type { Area, SellerStore } from '@pasar-desa/api-client';
  import { errorMessage, request, storeStatus } from '../lib/browser';
  let { store, areas, editing }: {store:SellerStore | null;areas:Area[];editing:boolean} = $props();
  let name = $state(untrack(() => store?.name ?? ''));
  let description = $state(untrack(() => store?.description ?? ''));
  let publicLocation = $state(untrack(() => store?.public_location ?? ''));
  let showContact = $state(untrack(() => Boolean(store?.public_contact)));
  let contact = $state(untrack(() => store?.public_contact ?? ''));
  let pickup = $state(untrack(() => store?.pickup === 1));
  let instructions = $state(untrack(() => store?.pickup_instructions ?? ''));
  let fees = $state(untrack(() => areas.map((area) => ({ id:area.id,name:area.name,
    selected:store?.areas.some((entry) => entry.area_id === area.id) ?? false,
    fee:store?.areas.find((entry) => entry.area_id === area.id)?.fee_idr ?? 0 }))));
  let step = $state(1);
  let busy = $state(false);
  let message = $state('');
  let failed = $state(false);
  const editable = $derived(editing || !store || store.status === 'rejected');
  async function save() {
    if (!editing && step < 3) {
      if (step === 2 && !pickup && !fees.some((row) => row.selected)) { failed = true; message = 'Pilih minimal satu cara penerimaan barang.'; return; }
      step++; message = ''; return;
    }
    busy = true; failed = false; message = '';
    try {
      await request<SellerStore>(editing ? '/seller/store' : '/stores/applications',{
        method: editing ? 'PATCH' : 'POST',body:{name,description,public_location:publicLocation,
          public_contact:showContact ? contact : null,pickup,pickup_instructions:pickup ? instructions : null,version:store?.version,
          areas:fees.filter((row) => row.selected).map((row) => ({area_id:row.id,fee_idr:row.fee}))},
      });
      location.reload();
    } catch (error) { failed = true; message = errorMessage(error); }
    finally { busy = false; }
  }
</script>
{#if store}
  <div class="panel mb-4">
    <h2>{store.name}</h2>
    <p class="chip mt-2">{storeStatus[store.status]}</p>
    {#if store.reason}<p class="muted mt-2">{store.reason}</p>{/if}
    {#if store.status === 'pending'}<p class="muted mt-2">Pengelola akan memeriksa profil dan keberadaan usaha.</p>{/if}
    {#if store.status === 'active' && !editing}<a class="button mt-3" href="/jual">Kelola toko</a>{/if}
    {#if store.status === 'suspended'}<a class="quiet-link" href="/bantuan">Hubungi pengelola</a>{/if}
    {#if editing}<a class="quiet-link" href={'/toko/'+store.slug}>Lihat profil publik</a>{/if}
  </div>
{/if}
{#if editable}
  <form class="panel stack" onsubmit={(event) => {event.preventDefault(); void save();}}>
    {#if !editing}<progress class="setup-meter" max="3" value={step} aria-label="Tahap pengajuan"></progress><p class="muted" aria-live="polite">Langkah {step} dari 3 · {['Identitas usaha','Lokasi dan layanan','Tinjau pengajuan'][step-1]}</p>{/if}
    {#if editing || step === 1}
      <label class="field">Nama usaha<input required minlength="3" maxlength="100" bind:value={name} /></label>
      <label class="field">Deskripsi usaha<textarea required minlength="10" maxlength="1500" bind:value={description}></textarea></label>
    {/if}
    {#if editing || step === 2}
      <label class="field">Lokasi yang boleh ditampilkan<input required minlength="3" maxlength="160" bind:value={publicLocation} /></label>
      <label class="toggle"><input type="checkbox" bind:checked={showContact} /> Tampilkan nomor WhatsApp usaha</label>
      {#if showContact}<label class="field">Nomor WhatsApp<input required type="tel" pattern={'\\+?[0-9]{8,16}'} bind:value={contact} /></label>{/if}
      <label class="toggle"><input type="checkbox" bind:checked={pickup} /> Pembeli dapat mengambil pesanan</label>
      {#if pickup}<label class="field">Petunjuk pengambilan<input required minlength="3" maxlength="300" bind:value={instructions} /></label>{/if}
      {#if fees.length}
        <fieldset class="stack"><legend class="font-bold">Area pengantaran</legend>
          {#each fees as row (row.id)}
            <div class="flex flex-wrap items-end gap-3">
              <label class="toggle"><input type="checkbox" bind:checked={row.selected} /> {row.name}</label>
              {#if row.selected}<label class="field">Tarif (rupiah)<input required type="number" min="0" max="1000000000" step="1" bind:value={row.fee} /></label>{/if}
            </div>
          {/each}
        </fieldset>
      {/if}
    {/if}
    {#if !editing && step === 3}
      <div><h2>{name}</h2><p class="mt-2">{description}</p><p class="muted mt-1">{publicLocation}</p>
        {#if pickup}<p class="mt-2 text-sm">Ambil sendiri · {instructions}</p>{/if}
        {#each fees.filter((row) => row.selected) as row (row.id)}<p class="text-sm">{row.name} · Rp{row.fee}</p>{/each}
        {#if showContact}<p class="text-sm">Nomor publik · {contact}</p>{/if}
      </div>
    {/if}
    <div class="form-actions">
      {#if !editing && step > 1}<button type="button" class="button button-secondary" onclick={() => {step--;message='';}}>Kembali</button>{/if}
      <button type="submit" class="button" disabled={busy}>{busy ? 'Menyimpan…' : editing ? 'Simpan profil' : step === 3 ? 'Kirim pengajuan' : 'Lanjutkan'}</button>
    </div>
    {#if message}<p class:notice-error={failed} class="notice" role={failed ? 'alert' : 'status'}>{message}</p>{/if}
  </form>
{/if}
