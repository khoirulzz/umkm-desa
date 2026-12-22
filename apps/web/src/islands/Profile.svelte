<script lang="ts">
  import { untrack } from 'svelte';
  import type { User } from '@pasar-desa/api-client';
  import { errorMessage, request } from '../lib/browser';
  let { profile }: {profile:User} = $props();
  let name = $state(untrack(() => profile.display_name));
  let phone = $state(untrack(() => profile.phone ?? ''));
  let busy = $state(false);
  let message = $state('');
  let failed = $state(false);
  async function save(logout = false) {
    busy = true; failed = false; message = '';
    try {
      if (logout) { await request('/auth/session',{method:'DELETE'}); location.assign('/'); }
      else { await request('/me',{method:'PATCH',body:{display_name:name,phone}}); window.dispatchEvent(new CustomEvent('profile-saved',{detail:name.trim()})); message = 'Profil disimpan.'; }
    } catch (error) { failed = true; message = errorMessage(error); }
    finally { busy = false; }
  }
</script>
<form class="panel stack max-w-lg" onsubmit={(event) => {event.preventDefault(); void save();}}>
  <label class="field">Nama<input autocomplete="name" required minlength="2" maxlength="80" bind:value={name} /></label>
  <label class="field">Nomor HP (opsional)<input type="tel" autocomplete="tel" pattern={'\\+?[0-9]{8,16}'} bind:value={phone} /></label>
  <div class="form-actions">
    <button class="button" type="submit" disabled={busy}>Simpan profil</button>
    <button class="button button-secondary" type="button" disabled={busy} onclick={() => save(true)}>Keluar</button>
  </div>
  {#if message}<p class="notice" class:notice-error={failed} role={failed ? 'alert' : 'status'}>{message}</p>{/if}
</form>
