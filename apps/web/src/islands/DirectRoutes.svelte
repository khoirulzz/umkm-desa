<script lang="ts">
  import type { Area } from '@pasar-desa/api-client';
  import { dateTime, errorMessage, request } from '../lib/browser';
  let { areas }: { areas: Area[] } = $props();
  const origins = $derived(areas.filter(area => area.parent_bps_code === '3326020013'));
  let from = $state('');
  let to = $state('');
  let km = $state<number>();
  let minutes = $state<number>();
  let busy = $state(false);
  let error = $state('');
  const origin = $derived(origins.find(area => area.id === from));
  const destination = $derived(areas.find(area => area.id === to));
  const routes = $derived(origin?.direct_routes ?? []);
  const current = $derived(routes.find(route => route.destination_id === to));

  function selectDestination(id: string) {
    to = id;
    const route = routes.find(item => item.destination_id === id);
    km = route ? route.road_m / 1000 : undefined;
    minutes = route?.travel_min;
    error = '';
  }
  async function save(remove: boolean) {
    if (busy || !origin || !destination) return;
    if (remove && !confirm('Hapus referensi '+origin.name+' → '+destination.name+'?')) return;
    busy = true;
    error = '';
    try {
      await request('/admin/direct-routes', {method:'POST', body:{
        origin_id:from, destination_id:to, revision:current?.revision, remove,
        ...(!remove && km != null ? {road_m:Math.round(km * 1000), travel_min:minutes} : {}),
      }});
      location.reload();
    } catch (cause) { error = errorMessage(cause); busy = false; }
  }
</script>

<form class="panel stack" onsubmit={event => {event.preventDefault(); void save(false);}}>
  <h2>Rute langsung</h2>
  <fieldset class="stack" disabled={busy}>
    <label class="field">Dari dusun
      <select required value={from} onchange={event => {from = event.currentTarget.value; selectDestination('');}}>
        <option value="">Pilih asal di Lambanggelun</option>
        {#each origins as area (area.id)}
          <option value={area.id}>{area.name.split(' · ').at(-1)} ({area.direct_routes?.length ?? 0} rute)</option>
        {/each}
      </select>
    </label>
    {#if origin}
      <label class="field">Ke desa atau dusun
        <select required value={to} onchange={event => selectDestination(event.currentTarget.value)}>
          <option value="">Pilih tujuan</option>
          {#each areas.filter(area => area.id !== from) as area (area.id)}
            <option value={area.id}>{area.name}</option>
          {/each}
        </select>
      </label>
      {#if destination}
        <p class="muted">Isi hasil pengecekan satu arah. Periksa titik awal dan akhir sebelum menyimpan.</p>
        <a class="quiet-link" target="_blank" rel="noreferrer" href={'https://www.google.com/maps/dir/?api=1&'+new URLSearchParams({
          origin:origin.name.split(' · ').reverse().join(', ')+', Paninggaran, Pekalongan',
          destination:destination.name.split(' · ').reverse().join(', ')+', Paninggaran, Pekalongan',
        })}>Cek rute di Google Maps</a>
        <div class="grid grid-cols-2 gap-3">
          <label class="field">Jarak (km)<input type="number" min="0.1" max="100" step="0.001" required bind:value={km}/></label>
          <label class="field">Waktu (menit)<input type="number" min="1" max="360" required bind:value={minutes}/></label>
        </div>
        {#if current}<p class="muted">Diperbarui {dateTime(new Date(current.updated_at).toISOString())}</p>{/if}
        <div class="form-actions">
          <button type="submit" class="button">{busy ? 'Memproses…' : 'Simpan rute'}</button>
          {#if current}<button type="button" class="button button-secondary" onclick={() => save(true)}>Hapus rute</button>{/if}
        </div>
      {/if}
      {#if routes.length}
        <h3>Rute tersimpan</h3>
        {#each routes as route (route.destination_id)}
          <button class="list-row text-left" type="button" onclick={() => selectDestination(route.destination_id)}>
            <span>{areas.find(area => area.id === route.destination_id)?.name}</span>
            <strong>{(route.road_m/1000).toLocaleString('id-ID')} km · {route.travel_min} menit</strong>
          </button>
        {/each}
      {/if}
    {/if}
    {#if error}<p class="notice notice-error" role="alert">{error}</p>{/if}
  </fieldset>
</form>
