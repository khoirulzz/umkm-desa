<script lang="ts">
  import { onMount } from 'svelte';
  import type { PublicConfig } from '@pasar-desa/api-client';
  import { request } from '../lib/browser';
  let { config, next, returnPath }: {config:NonNullable<PublicConfig['identity']>;next:string;returnPath:string} = $props();
  let email = $state('');
  let message = $state('');
  let busy = $state(false);
  let problem = $state(false);
  let completing = $state(false);
  let client: ReturnType<typeof setup> | undefined;
  async function setup() {
    const [app,auth] = await Promise.all([import('firebase/app'),import('firebase/auth')]);
    const active = app.getApps()[0] ?? app.initializeApp(config);
    const account = auth.getAuth(active);
    await auth.setPersistence(account,auth.inMemoryPersistence);
    return {auth,account};
  }
  function sdk() { return client ??= setup(); }
  onMount(() => {
    const search = new URL(location.href).searchParams;
    completing = search.has('oobCode') && search.get('mode') === 'signIn';
  });
  async function signIn(kind: 'google' | 'email') {
    busy = true; message = ''; problem = false;
    try {
      const {auth,account} = await sdk();
      if (kind === 'email' && !completing) {
        await auth.sendSignInLinkToEmail(account,email,{url:new URL(returnPath,location.origin).href,handleCodeInApp:true});
        message = 'Jika alamat dapat digunakan, periksa kotak masuk untuk tautan masuk.';
        return;
      }
      const result = kind === 'google'
        ? await auth.signInWithPopup(account,new auth.GoogleAuthProvider())
        : await auth.signInWithEmailLink(account,email,location.href);
      const id_token = await result.user.getIdToken();
      await request('/auth/session',{method:'POST',body:{id_token}});
      await auth.signOut(account).catch(() => undefined);
      location.replace(next);
    } catch {
      problem = true;
      message = 'Masuk belum berhasil. Periksa tautan atau ulangi proses masuk.';
    } finally { busy = false; }
  }
</script>
<div class="stack mt-5">
  {#if !completing}<button type="button" class="button button-secondary" disabled={busy} onclick={() => signIn('google')}>Masuk dengan Google</button>{/if}
  <form class="stack" onsubmit={(event) => {event.preventDefault(); void signIn('email');}}>
    <label class="field">{completing ? 'Masukkan kembali alamat email' : 'Alamat email'}<input type="email" autocomplete="email" maxlength="254" required bind:value={email} /></label>
    <button class="button" type="submit" disabled={busy}>{busy ? 'Memproses…' : completing ? 'Selesaikan masuk' : 'Kirim tautan masuk'}</button>
  </form>
  {#if message}<p class:notice-error={problem} class="notice" role={problem ? 'alert' : 'status'}>{message}</p>{/if}
</div>
