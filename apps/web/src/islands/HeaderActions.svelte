<script lang="ts">
  import { Bell, ShoppingBag, UserRound } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { request, csrfCookie } from '../lib/browser';
  import { cartEvent, readCart } from '../lib/cart';
  let count = $state(0);
  let unread = $state(0);
  let signedIn = $state(false);
  onMount(() => {
    const update = () => { count = readCart().reduce((sum,row) => sum + row.quantity,0); };
    const notifications = async () => {
      if (!csrfCookie() || document.hidden) return;
      try {
        unread = (await request<{ unread:number }>('/notifications/unread')).data.unread;
        signedIn = true;
      } catch { signedIn = false; }
    };
    update();
    void notifications();
    const timer = window.setInterval(notifications,60_000);
    window.addEventListener(cartEvent,update);
    window.addEventListener('storage',update);
    document.addEventListener('visibilitychange',notifications);
    return () => {
      clearInterval(timer);
      window.removeEventListener(cartEvent,update);
      window.removeEventListener('storage',update);
      document.removeEventListener('visibilitychange',notifications);
    };
  });
</script>
<div class="flex items-center gap-1 md:gap-2">
  {#if signedIn}
    <a class="icon-button" href="/akun/notifikasi" aria-label={unread ? `Notifikasi, ${unread} belum dibaca` : 'Notifikasi'}><Bell size={20} aria-hidden="true" />{#if unread}<span class="count-dot" aria-hidden="true">{unread}</span>{/if}</a>
  {/if}
  <a class="icon-button hidden! lg:inline-flex!" href="/akun" aria-label="Akun"><UserRound size={21} aria-hidden="true" /></a>
  <a class="icon-button" href="/keranjang" aria-label={count ? `Keranjang, ${count} barang` : 'Keranjang'}><ShoppingBag size={21} aria-hidden="true" />{#if count}<span class="count-dot" aria-hidden="true">{count > 99 ? '99+' : count}</span>{/if}</a>
</div>
