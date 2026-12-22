<script lang="ts">
  import { untrack } from 'svelte';
  import type { Area, SellerStore } from '@pasar-desa/api-client';
  import { errorMessage, money, request, storeStatus } from '../lib/browser';
  let { store, areas, editing }: {store:SellerStore | null;areas:Area[];editing:boolean} = $props();
  let name = $state(untrack(() => store?.name ?? ''));
  let description = $state(untrack(() => store?.description ?? ''));
  let publicLocation = $state(untrack(() => store?.public_location ?? ''));
  let showContact = $state(untrack(() => Boolean(store?.public_contact)));
  let contact = $state(untrack(() => store?.public_contact ?? ''));
  let pickup = $state(untrack(() => store?.pickup === 1));
  let instructions = $state(untrack(() => store?.pickup_instructions ?? ''));
  let originId = $state(untrack(() => store?.origin_area_id ?? ''));
  const origins = $derived(areas.filter(area => area.parent_bps_code === '3326020013'));
  const origin = $derived(origins.find(area => area.id === originId));
  let fees = $state(untrack(() => areas.map((area) => ({ id:area.id,name:area.name,latitude:area.latitude,longitude:area.longitude,
    parent:area.parent_name,referenceMeters:area.reference_road_m,referenceMinutes:area.reference_travel_min,
    viaCenter:Boolean(store?.areas.find(entry => entry.area_id === area.id)?.via_center),
    selected:store?.areas.some((entry) => entry.area_id === area.id) ?? false,
    fee:store?.areas.find((entry) => entry.area_id === area.id)?.fee_idr ?? 0,
    dynamic: Boolean(store?.areas.find((entry) => entry.area_id === area.id)?.road_m),
    km: (store?.areas.find((entry) => entry.area_id === area.id)?.road_m ?? 0) / 1000,
    minutes: store?.areas.find((entry) => entry.area_id === area.id)?.travel_min ?? 0,
    perKm: store?.areas.find((entry) => entry.area_id === area.id)?.per_km_idr ?? 0,
    perMinute: store?.areas.find((entry) => entry.area_id === area.id)?.per_min_idr ?? 0 }))));
  const available = $derived(fees.filter(row => !row.selected));
  const parentVillages = $derived([...new Set(available.flatMap(row => row.parent ? [row.parent] : []))].sort());
  type Zone = typeof fees[number];
  function directRoute(row: Zone) {
    return origin?.direct_routes?.find(item => item.destination_id === row.id);
  }
  function useDirectRoute(row: Zone) {
    const direct = directRoute(row);
    if (!direct) return;
    row.viaCenter = false;
    row.km = direct.road_m / 1000;
    row.minutes = direct.travel_min;
  }
  function referenceRoute(row: Zone) {
    if (!origin || origin.id === row.id || origin.reference_road_m == null || row.referenceMeters == null) return null;
    const from = origin.reference_road_m;
    const to = row.referenceMeters;
    const fromMinutes = from < 100 ? 1 : origin.reference_travel_min;
    const toMinutes = to === 0 ? 0 : to < 100 ? 1 : row.referenceMinutes;
    if (fromMinutes == null || toMinutes == null) return null;
    return {km:Math.max(100, from + to) / 1000, minutes:fromMinutes + toMinutes};
  }
  function route(row: Zone) {
    return (row.viaCenter && referenceRoute(row)) || {km:row.km,minutes:row.minutes};
  }
  function changeOrigin(id: string) {
    originId = id;
    for (const row of fees) {
      if (row.dynamic && !row.viaCenter) {
        row.km = 0;
        row.minutes = 0;
        useDirectRoute(row);
      } else if (row.viaCenter && !referenceRoute(row)) {
        row.viaCenter = false;
        row.km = 0;
        row.minutes = 0;
      }
    }
  }
  function estimatedFee(row: Zone) {
    if (!row.dynamic) return row.fee;
    const {km,minutes} = route(row);
    const total = row.fee + Math.ceil(Math.round(km * 1000) * row.perKm / 1000) + minutes * row.perMinute;
    return Math.min(1_000_000_000, Math.ceil(total / 500) * 500);
  }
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
        method: editing ? 'PATCH' : 'POST',body:{name,description,public_location:publicLocation,origin_area_id:originId || null,
          public_contact:showContact ? contact : null,pickup,pickup_instructions:pickup ? instructions : null,version:store?.version,
          areas:fees.filter((row) => row.selected).map((row) => ({
            area_id:row.id,fee_idr:row.fee,
            ...(row.dynamic ? {via_center:row.viaCenter,road_m:Math.round(route(row).km*1000),travel_min:route(row).minutes,per_km_idr:row.perKm,per_min_idr:row.perMinute} : {}),
          }))},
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
      <label class="field">Dusun asal toko di Lambanggelun
        <select value={originId} onchange={event => changeOrigin(event.currentTarget.value)}>
          <option value="">Atur rute sendiri</option>
          {#each origins as place (place.id)}
            <option value={place.id}>{place.name.split(' · ').at(-1)}</option>
          {/each}
        </select>
      </label>
      <label class="field">Lokasi yang boleh ditampilkan<input required minlength="3" maxlength="160" bind:value={publicLocation} /></label>
      <label class="toggle"><input type="checkbox" bind:checked={showContact} /> Tampilkan nomor WhatsApp usaha</label>
      {#if showContact}<label class="field">Nomor WhatsApp<input required type="tel" pattern={'\\+?[0-9]{8,16}'} bind:value={contact} /></label>{/if}
      <label class="toggle"><input type="checkbox" bind:checked={pickup} /> Pembeli dapat mengambil pesanan</label>
      {#if pickup}<label class="field">Petunjuk pengambilan<input required minlength="3" maxlength="300" bind:value={instructions} /></label>{/if}
      {#if fees.length}
        <fieldset class="stack"><legend class="font-bold">Area pengantaran</legend>
          <label class="field">Tambah desa atau dusun
            <select value="" onchange={event => {
              const zone = fees.find(row => row.id === event.currentTarget.value);
              if (zone) {
                zone.selected = true;
                if (!zone.km && !zone.viaCenter) useDirectRoute(zone);
              }
              event.currentTarget.value = '';
            }}>
              <option value="">Pilih area di Kecamatan Paninggaran</option>
              <optgroup label="Desa dan zona lainnya">
                {#each available.filter(row => !row.parent) as row (row.id)}<option value={row.id}>{row.name}</option>{/each}
              </optgroup>
              {#each parentVillages as parent (parent)}
                <optgroup label={'Dusun / dukuh · '+parent}>
                  {#each available.filter(row => row.parent === parent) as row (row.id)}
                    <option value={row.id}>{row.name}</option>
                  {/each}
                </optgroup>
              {/each}
            </select>
          </label>
          {#each fees.filter(row => row.selected) as row (row.id)}
            <section class="stack border-t pt-3">
              <div class="group-top"><strong>{row.name}</strong><button class="quiet-link" type="button" onclick={() => row.selected = false}>Nonaktifkan</button></div>
              {#if originId === row.id}
                <p class="muted">Satu dusun dengan toko. Gunakan tarif lokal atau masukkan jarak langsung.</p>
              {/if}
              <label class="toggle"><input type="checkbox" bind:checked={row.dynamic}/> Hitung dari rute</label>
              <label class="field">{row.dynamic ? 'Biaya dasar (Rp)' : 'Tarif tetap (Rp)'}<input required type="number" min="0" max="1000000000" step="1" bind:value={row.fee} /></label>
              {#if row.dynamic}
                {@const estimate = referenceRoute(row)}
                {@const direct = directRoute(row)}
                {#if direct}
                  <div class="notice stack">
                    <strong>Rute langsung · {(direct.road_m / 1000).toLocaleString('id-ID')} km · {direct.travel_min} menit</strong>
                    {#if !row.viaCenter && Math.round(row.km * 1000) === direct.road_m && row.minutes === direct.travel_min}
                      <span>Jarak dan waktu sesuai data pengelola.</span>
                    {:else}
                      <button class="button button-secondary" type="button" onclick={() => useDirectRoute(row)}>Pakai rute langsung</button>
                    {/if}
                  </div>
                {/if}
                {#if estimate}
                  <label class="toggle"><input type="checkbox" bind:checked={row.viaCenter}/> Gunakan estimasi lewat pusat Lambanggelun</label>
                  <p class="muted" aria-live="polite">{estimate.km.toLocaleString('id-ID')} km · {estimate.minutes} menit. Jika ada jalan pintas, isi jarak langsung.</p>
                {:else if !direct && originId && originId !== row.id}
                  <p class="muted">Data rute belum lengkap. Isi jarak dan waktu dari toko.</p>
                {:else if !originId && row.referenceMeters != null}
                  <p class="muted">Dari pusat Lambanggelun · {(row.referenceMeters / 1000).toLocaleString('id-ID')} km</p>
                  {#if row.referenceMeters >= 100 && row.referenceMinutes != null}
                    <button class="button button-secondary" type="button" onclick={() => {
                      row.km = row.referenceMeters! / 1000;
                      row.minutes = row.referenceMinutes!;
                    }}>Isi dari referensi pusat desa</button>
                  {/if}
                {/if}
                {#if !row.viaCenter || !estimate}
                  <label class="field">Jarak jalan (km)<input required type="number" min="0.1" max="100" step="0.001" bind:value={row.km}/></label>
                  <label class="field">Waktu tempuh (menit)<input required type="number" min="1" max="360" bind:value={row.minutes}/></label>
                {/if}
                <a class="quiet-link" target="_blank" rel="noreferrer" href={'https://www.google.com/maps/dir/?api=1&'+new URLSearchParams({
                  ...(origin ? {origin:origin.name.split(' · ').reverse().join(', ')+', Paninggaran, Pekalongan'} : {}),
                  destination:row.name.split(' · ').reverse().join(', ')+', Paninggaran, Pekalongan',
                })}>Cek jalan di Google Maps</a>
                <label class="field">Tarif per km (Rp)<input required type="number" min="0" max="100000" bind:value={row.perKm}/></label>
                <label class="field">Tarif per menit (Rp)<input required type="number" min="0" max="10000" bind:value={row.perMinute}/></label>
                <p><strong>{money(estimatedFee(row))}</strong> · dibulatkan ke atas per Rp500</p>
              {/if}
            </section>
          {/each}
        </fieldset>
      {/if}
    {/if}
    {#if !editing && step === 3}
      <div><h2>{name}</h2><p class="mt-2">{description}</p><p class="muted mt-1">{publicLocation}</p>
        {#if origin}<p class="muted">Asal pengantaran · {origin.name}</p>{/if}
        {#if pickup}<p class="mt-2 text-sm">Ambil sendiri · {instructions}</p>{/if}
        {#each fees.filter((row) => row.selected) as row (row.id)}<p class="text-sm">{row.name} · {money(estimatedFee(row))}</p>{/each}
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
