<script lang="ts">
  import { errorMessage, request } from '../lib/browser';
  let { kind, target }: {kind:string;target:string|null} = $props();
  let description = $state('');
  let busy = $state(false);
  let message = $state('');
  let done = $state(false);
  async function send() {
    busy=true;message='';
    try {
      const result=(await request<{id:string}>('/reports',{method:'POST',body:{target_type:kind,target_id:target,description}})).data;
      done=true;message='Laporan diterima. Nomor laporan '+result.id+'.';
    } catch (error) {message=errorMessage(error);}
    finally {busy=false;}
  }
</script>
{#if !done}
  <form class="stack" onsubmit={(event) => {event.preventDefault();void send();}}>
    <label class="field">Ceritakan kendalanya<textarea required minlength="10" maxlength="1000" bind:value={description}></textarea></label>
    <button type="submit" class="button w-fit" disabled={busy}>{busy ? 'Mengirim…' : 'Kirim laporan'}</button>
  </form>
{/if}
{#if message}<p class="notice mt-3 text-wrap" class:notice-error={!done} role={done ? 'status' : 'alert'}>{message}</p>{/if}
