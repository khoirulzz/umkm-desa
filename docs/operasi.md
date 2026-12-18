# Operasi dan pemeriksaan pilot

## Staging

Buat dua Worker, D1, bucket R2 karantina dan bucket R2 publik khusus staging. Gunakan project Firebase uji dengan Google dan tautan email, aktifkan domain aplikasi dan URL callback yang sesuai, lalu uji pemulihan akun. Pasang Cloudflare Access pada web staging. Worker API hanya dapat dipanggil lewat `MARKET_API`.

Konfigurasi lokal tercantum dalam `apps/api/wrangler.toml` dan `apps/web/wrangler.jsonc`. Buat konfigurasi Wrangler khusus lingkungan dengan nama resource aktual. Pertahankan nama binding. Tetapkan `APP_ORIGIN`, `ENVIRONMENT`, `VILLAGE_SLUG`, identitas Firebase, dan kanal bantuan yang disetujui. Biarkan kanal SID kosong di staging. Gunakan Cloudflare Worker Secrets untuk `QUOTE_SIGNING_KEY`. Untuk produksi, deploy API sebelum web. Untuk Astro, deploy dari konfigurasi hasil build adapter dan pastikan aset statis terikat pada konfigurasi tersebut. Simpan konfigurasi dan secret produksi lewat akses operator yang sesuai.

Kedua bucket R2 harus privat, tanpa r2.dev atau domain publik. Foto publik disajikan lewat Worker `/api/v1/media/...` hanya selama foto dan produk berstatus terbit serta toko aktif. Respons foto tidak disimpan di cache bersama atau browser. Jangan pakai `MEDIA_BASE_URL`; Worker tidak memakai konfigurasi lama itu agar moderasi tetap berlaku untuk tautan gambar langsung.

Lakukan migrasi additive lebih dahulu. Aktifkan hitungan kunjungan dan aktivitas browser melalui `ANALYTICS_ENABLED=true` setelah memeriksa kuota tulis. Hitungan pesanan, pengajuan toko, dan penerbitan produk dicatat bersama transaksi D1. Jalankan smoke test kesehatan, akses publik dan privat, konkurensi, expiry yang dipicu Cron, gambar dan output HTML. Jalankan benchmark CPU serta kuota D1/R2 dengan volume pilot. Ukur Web Vitals di perangkat nyata, lalu tetapkan ambang observabilitas error, backlog, storage, dan kuota. Seluruh tindakan pada tahap ini memakai data fiktif.

### Gate sebelum uji staging

1. Gunakan Worker `pasar-web-staging` dan `pasar-api-staging`, dengan database dan dua bucket khusus staging. Worker API tidak punya route publik atau preview URL; `MARKET_API` pada Worker web hanya mengarah ke API staging. Pastikan Access melindungi **seluruh hostname** web staging sebelum membuka akses, termasuk rute API. Jangan aktifkan kebijakan Access untuk seluruh akun.
2. Gunakan `ENVIRONMENT=staging` di kedua Worker, `APP_ORIGIN` yang sama, project Firebase uji dengan kata `staging` pada ID, serta secret quote yang baru. Kosongkan `SID_URL` di kedua Worker dan biarkan analitik nonaktif. Migrasikan serta isi hanya D1 staging dengan fixture fiktif `database/seeds/demo.sql`; jangan salin database atau sesi dari production.
3. Jalankan smoke berikut setelah memasukkan kredensial service token untuk aplikasi Access staging saja melalui pengelola rahasia. Jangan taruh token di command line, Git, log, atau chat.

   ```sh
   node --test tests/e2e/staging-smoke.test.mjs
   # Dari shell yang sudah menerima empat variabel lingkungan:
   # PASAR_STAGING_ORIGIN, PASAR_STAGING_FIREBASE_PROJECT,
   # CF_ACCESS_CLIENT_ID, CF_ACCESS_CLIENT_SECRET
   node tests/e2e/staging-smoke.mjs
   ```

4. Lanjutkan dengan akun fiktif di browser: login Google dan tautan email, checkout pickup/COD, unggah → moderasi → tampilkan foto, lalu verifikasi tak ada foto karantina yang publik. Untuk Cron, buat satu pesanan `pending` melewati batas konfirmasi dan satu yang masih berlaku. Biarkan jadwal Workers berjalan; cocokkan log jadwal dengan perubahan status, pembayaran void, dan stok yang kembali tepat sekali. Validasi lagi setelah jadwal berikutnya.
5. Catat URL staging, commit, waktu, dan hasil. Smoke hanya memakai GET; tidak membuktikan login Firebase nyata, upload R2, Cron terjadwal, batas kuota, atau rollback. Jangan gunakan hasilnya untuk menyatakan siap production.

[Akses staging Workers](https://developers.cloudflare.com/workers/configuration/cloudflare-access/) · [Service token Access](https://developers.cloudflare.com/cloudflare-one/access-controls/service-credentials/service-tokens/)

## Pemulihan

Simpan tanda Time Travel D1 sebelum migrasi dan catat versi Worker yang cocok dengan skema. Simpan ekspor D1 terenkripsi dengan retensi yang disetujui pengelola. Simpan inventaris serta salinan objek R2 secara terpisah. Pada staging, pulihkan salinan, cek jumlah pesanan dan nilai tunai, lalu cek relasi item, mutasi stok, dan objek media.

Untuk masalah aplikasi, rollback versi Worker yang kompatibel dengan skema. Untuk masalah data, hentikan perubahan, ambil ekspor keadaan terkini, tentukan selisih transaksi, dan minta persetujuan operator sebelum restore. Setelah restore, rekonsiliasi pesanan dan stok menggunakan ID pesanan, riwayat transisi, mutasi stok, dan idempotency key.

## Pilot dan rilis

Selesaikan keputusan legal, domain, pemilik operasional, metode verifikasi, retensi, ongkir dan kontak bantuan sebelum mengumpulkan data nyata. Setelah uji pengguna, periksa WCAG, waktu muat ponsel, SEO, backup/restore, dan rollback. Sambungkan tautan SID setelah pemilik proyek menyetujui rilis.
