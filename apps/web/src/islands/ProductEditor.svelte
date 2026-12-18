<script lang="ts">
  import { untrack } from 'svelte';
  import { onMount } from 'svelte';
  import type { Category, SellerProduct, Variant } from '@pasar-desa/api-client';
  import { dateTime, errorMessage, money, orderStatus, productStatus, request } from '../lib/browser';
  const movementLabels: Record<string,string> = {reserve:'Stok dipesan',release:'Stok dikembalikan',adjust:'Penyesuaian stok'};
  function movementReason(kind:string, reason?:string|null) {
    if (kind === 'release' && reason && orderStatus[reason]) return orderStatus[reason];
    return reason || movementLabels[kind] || kind;
  }
  let { initial, categories, readOnly }: {initial:SellerProduct|null;categories:Category[];readOnly:boolean} = $props();
  type EditVariant = { key:string; id?:string; label:string; price_idr:number; stock:number; version?:number };
  let product = $state(untrack(() => initial));
  let name = $state(untrack(() => initial?.name ?? ''));
  let description = $state(untrack(() => initial?.description ?? ''));
  let category = $state(untrack(() => initial?.category_id ?? ''));
  let variants = $state<EditVariant[]>(untrack(() => initial?.variants.filter((row) => row.active).map((row) => ({...row,key:row.id})) ??
    [{key:'default',label:'Standar',price_idr:0,stock:0}]));
  let images = $state(untrack(() => initial?.images.map((row) => ({...row})) ?? []));
  let newImage = $state<File | undefined>();
  let alt = $state('');
  let busy = $state(false);
  let message = $state('');
  let failed = $state(false);
  let preview = $state(false);
  let dirty = $state(false);
  let stockTarget = $state<EditVariant | null>(null);
  let delta = $state(0);
  let reason = $state('');
  let stockKey = '';
  let dialog = $state<HTMLDialogElement>();
  const locked = $derived(readOnly || product?.status === 'blocked');
  onMount(() => {
    const warn = (event: BeforeUnloadEvent) => { if (dirty) event.preventDefault(); };
    window.addEventListener('beforeunload',warn);
    return () => window.removeEventListener('beforeunload',warn);
  });
  function apply(value: SellerProduct) {
    product = value;
    variants = value.variants.filter((row) => row.active).map((row) => ({...row,key:row.id}));
    images = value.images.map((row) => ({...row}));
    dirty = false;
  }
  async function save(publish = false) {
    busy = true; failed = false; message = '';
    try {
      if (!product || dirty) {
        const saved = (await request<SellerProduct>(product ? '/seller/products/'+product.id : '/seller/products',{
          method:product ? 'PATCH' : 'POST',body:{name,description,category_id:category,version:product?.version,
            variants:variants.map(({id,label,price_idr,stock}) => ({id,label,price_idr,stock})),images},
        })).data;
        apply(saved);
        history.replaceState(null,'','/jual/produk/'+saved.id);
      }
      if (publish && product) apply((await request<SellerProduct>('/seller/products/'+product.id+'/publish',
        {method:'POST',body:{version:product.version}})).data);
      message = publish ? 'Produk diterbitkan.' : 'Perubahan produk disimpan.';
    } catch (error) { failed = true; message = errorMessage(error); }
    finally { busy = false; }
  }
  async function archive() {
    if (!product || !window.confirm('Arsipkan '+product.name+'? Produk akan hilang dari katalog.')) return;
    busy = true; failed = false; message = '';
    try {
      apply((await request<SellerProduct>('/seller/products/'+product.id+'/archive',{method:'POST',body:{version:product.version}})).data);
      message = 'Produk diarsipkan.';
    } catch (error) { failed = true; message = errorMessage(error); }
    finally { busy = false; }
  }
  async function photo() {
    if (!newImage || !alt.trim() || images.length >= 5) return;
    busy = true; failed = false; message = '';
    try {
      if (newImage.size > 15 * 1024 * 1024) throw new Error('Ukuran foto sumber melebihi 15 MB.');
      const bitmap = await createImageBitmap(newImage);
      const scale = Math.min(1,1600/bitmap.width,1600/bitmap.height);
      const canvas = document.createElement('canvas');
      canvas.width = Math.max(1,Math.round(bitmap.width*scale)); canvas.height = Math.max(1,Math.round(bitmap.height*scale));
      const context = canvas.getContext('2d');
      if (!context) throw new Error('Foto gagal diproses.');
      context.fillStyle = '#fff';context.fillRect(0,0,canvas.width,canvas.height);
      context.drawImage(bitmap,0,0,canvas.width,canvas.height);
      bitmap.close();
      const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve,'image/jpeg',0.8));
      if (!blob || blob.size > 2 * 1024 * 1024) throw new Error('Foto terkompresi melebihi 2 MB.');
      const uploaded = (await request<{media_id:string}>('/seller/media',{method:'POST',body:blob})).data;
      images.push({media_id:uploaded.media_id,alt_text:alt.trim()});
      dirty = true; alt = ''; newImage = undefined;
      message = 'Foto berhasil diunggah.';
    } catch (error) { failed = true; message = error instanceof Error && error.message ? error.message : 'Foto belum berhasil diunggah.'; }
    finally { busy = false; }
  }
  function move(index:number,next:number) {
    const replacement = [...images];
    [replacement[index],replacement[next]] = [replacement[next],replacement[index]];
    images = replacement; dirty = true;
  }
  function adjust(row:EditVariant) {
    stockTarget = row; delta = 0; reason = ''; stockKey = crypto.randomUUID(); dialog?.showModal();
  }
  async function saveStock() {
    if (!stockTarget?.id || !delta) return;
    busy = true; failed = false; message = '';
    try {
      const result = (await request<Variant>('/seller/variants/'+stockTarget.id+'/adjust-stock',{method:'POST',
        body:{idempotency_key:stockKey,version:stockTarget.version,delta,reason}})).data;
      stockTarget.stock = result.stock; stockTarget.version = result.version;
      if (product) product.movements = [{kind:'adjust',delta,reason,label:stockTarget.label,created_at:new Date().toISOString()},...product.movements];
      dialog?.close(); message = 'Stok berhasil disesuaikan.';
    } catch (error) { failed = true; message = errorMessage(error); }
    finally { busy = false; }
  }
</script>
{#if product}
  <div class="mb-4 flex flex-wrap items-center gap-2">
    <span class="chip">{productStatus[product.status]}</span>
    {#if product.status === 'published'}<a class="quiet-link" href={'/produk/'+product.slug}>Lihat di katalog</a>{/if}
  </div>
  {#if product.reason}<p class="notice mb-4">{product.reason} <a href="/bantuan" class="quiet-link">Bantuan</a></p>{/if}
{/if}
{#if message}<p class="notice mb-4" class:notice-error={failed} role={failed ? 'alert' : 'status'}>{message}</p>{/if}
<div class="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_290px]">
  <form class="panel stack" oninput={() => dirty = true} onsubmit={(event) => {event.preventDefault(); void save((event.submitter as HTMLButtonElement | null)?.value === 'publish');}}>
    <fieldset class="stack" disabled={locked || busy}>
      <label class="field">Nama produk<input required minlength="2" maxlength="120" bind:value={name} /></label>
      <label class="field">Kategori<select required bind:value={category}><option value="">Pilih kategori</option>
        {#each categories as row (row.id)}<option value={row.id}>{row.name}</option>{/each}
      </select></label>
      <label class="field">Deskripsi<textarea required minlength="3" maxlength="3000" bind:value={description}></textarea></label>
      <h2>Harga dan stok</h2>
      {#each variants as row,index (row.key)}
        <div class="stack rounded-lg border border-border p-3">
          <label class="field">Nama varian<input required maxlength="80" bind:value={row.label} /></label>
          <div class="grid grid-cols-2 gap-2">
            <label class="field">Harga (rupiah)<input required type="number" min="1" max="1000000000" step="1" bind:value={row.price_idr} /></label>
            {#if row.id}<div><p class="text-sm font-semibold">Stok · {row.stock}</p><button type="button" class="quiet-link" onclick={() => adjust(row)}>Sesuaikan stok</button></div>
            {:else}<label class="field">Stok awal<input required type="number" min="0" max="1000000" step="1" bind:value={row.stock} /></label>{/if}
          </div>
          {#if variants.length > 1}<button type="button" class="quiet-link w-fit" onclick={() => {variants.splice(index,1);dirty=true;}}>Hapus varian</button>{/if}
        </div>
      {/each}
      {#if variants.length < 20}<button type="button" class="button button-secondary w-fit" onclick={() => {variants.push({key:crypto.randomUUID(),label:'',price_idr:0,stock:0});dirty=true;}}>Tambah varian</button>{/if}
    </fieldset>
    {#if !locked}<div class="form-actions">
      <button type="submit" class="button button-secondary" disabled={busy}>{product?.status === 'published' ? 'Simpan perubahan' : 'Simpan draf'}</button>
      <button type="submit" value="publish" class="button" disabled={busy || !images.length}>Terbitkan produk</button>
      {#if product && ['draft','published'].includes(product.status)}<button type="button" class="quiet-link" disabled={busy} onclick={archive}>Arsipkan</button>{/if}
    </div>{/if}
  </form>
  <section class="panel stack">
    <h2>Foto produk</h2>
    {#each images as image,index (image.media_id)}
      <div class="list-row">
        <img class="size-14 rounded object-cover" src={'/api/v1/seller/media/'+image.media_id} alt={image.alt_text} />
        <p class="muted">{index === 0 ? 'Foto utama' : 'Foto '+(index+1)}</p>
        {#if !locked}<div class="form-actions">
          {#if index > 0}<button type="button" class="quiet-link" onclick={() => move(index,index-1)}>Naik</button>{/if}
          {#if index < images.length-1}<button type="button" class="quiet-link" onclick={() => move(index,index+1)}>Turun</button>{/if}
          <button type="button" class="quiet-link" onclick={() => {images.splice(index,1);dirty=true;}}>Hapus</button>
        </div>{/if}
      </div>
    {/each}
    {#if !locked && images.length < 5}
      <label class="field">Pilih foto JPEG, PNG, atau WebP<input type="file" accept="image/jpeg,image/png,image/webp" onchange={(event) => newImage=event.currentTarget.files?.[0]} /></label>
      <label class="field">Deskripsi foto<input maxlength="180" placeholder="Contoh: tampak depan kemasan" bind:value={alt} /></label>
      <button class="button button-secondary" type="button" disabled={busy || !newImage || !alt.trim()} onclick={photo}>{busy ? 'Memproses…' : 'Unggah foto'}</button>
    {/if}
    {#if !images.length}<p class="muted">Produk membutuhkan minimal satu foto sebelum terbit.</p>{/if}
    <button class="quiet-link" type="button" onclick={() => preview = !preview}>{preview ? 'Tutup pratinjau' : 'Pratinjau produk'}</button>
    {#if preview}
      <div class="border-t border-border pt-3">
        {#if images[0]}<img class="product-photo rounded-lg" src={'/api/v1/seller/media/'+images[0].media_id} alt={images[0].alt_text} />{/if}
        <h3 class="mt-2">{name || 'Nama produk'}</h3><p class="price">{money(Math.min(...variants.map((row) => row.price_idr || 0)))}</p><p class="muted text-wrap">{description}</p>
      </div>
    {/if}
  </section>
</div>
{#if product?.movements?.length}
  <section class="panel mt-4"><h2>Riwayat stok</h2>
    {#each product.movements as row,index (index)}<div class="list-row"><p>{row.label} · {row.delta > 0 ? '+' : ''}{row.delta} <span class="muted">{movementReason(row.kind,row.reason)}</span></p><time class="muted" datetime={row.created_at}>{dateTime(row.created_at)}</time></div>{/each}
  </section>
{/if}
<dialog bind:this={dialog} aria-labelledby="judul-stok" class="panel m-auto w-[min(92vw,490px)] backdrop:bg-black/40">
  <form class="stack" onsubmit={(event) => {event.preventDefault(); void saveStock();}}>
    <h2 id="judul-stok">Sesuaikan stok {stockTarget?.label ?? ''}</h2>
    <p class="muted">Stok {stockTarget?.stock ?? 0} → {(stockTarget?.stock ?? 0)+(delta ?? 0)}</p>
    <label class="field">Perubahan jumlah<input required type="number" step="1" min={-(stockTarget?.stock ?? 0)} max="1000000" bind:value={delta} /></label>
    <label class="field">Alasan<input required minlength="3" maxlength="250" bind:value={reason} /></label>
    {#if failed && message}<p class="notice notice-error" role="alert">{message}</p>{/if}
    <div class="form-actions"><button type="button" class="button button-secondary" onclick={() => dialog?.close()}>Kembali</button><button type="submit" class="button" disabled={busy || !delta}>Simpan stok</button></div>
  </form>
</dialog>
