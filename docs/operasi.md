# Operasi dan pemeriksaan pilot

## Staging

Buat dua Worker, D1, bucket R2 karantina dan bucket R2 publik khusus staging. Gunakan project Firebase uji dengan Google dan tautan email, aktifkan domain aplikasi dan URL callback yang sesuai, lalu uji pemulihan akun. Pasang Cloudflare Access pada web staging. Worker API hanya dapat dipanggil lewat `MARKET_API`.

Konfigurasi lokal tercantum dalam `apps/api/wrangler.toml` dan `apps/web/wrangler.jsonc`. Buat konfigurasi Wrangler khusus lingkungan dengan nama resource aktual. Pertahankan nama binding. Tetapkan `APP_ORIGIN`, `ENVIRONMENT`, `VILLAGE_SLUG`, `MEDIA_BASE_URL`, identitas Firebase, dan kanal SID/bantuan yang disetujui. Gunakan Cloudflare Worker Secrets untuk `QUOTE_SIGNING_KEY`. Untuk produksi, deploy API sebelum web. Untuk Astro, deploy dari konfigurasi hasil build adapter dan pastikan aset statis terikat pada konfigurasi tersebut. Simpan konfigurasi dan secret produksi lewat akses operator yang sesuai.

Lakukan migrasi additive lebih dahulu. Aktifkan hitungan kunjungan dan aktivitas browser melalui `ANALYTICS_ENABLED=true` setelah memeriksa kuota tulis. Hitungan pesanan, pengajuan toko, dan penerbitan produk dicatat bersama transaksi D1. Jalankan smoke test kesehatan, akses publik dan privat, konkurensi, expiry yang dipicu Cron, gambar dan output HTML. Jalankan benchmark CPU serta kuota D1/R2 dengan volume pilot. Ukur Web Vitals di perangkat nyata, lalu tetapkan ambang observabilitas error, backlog, storage, dan kuota. Seluruh tindakan pada tahap ini memakai data fiktif.

## Pemulihan

Simpan tanda Time Travel D1 sebelum migrasi dan catat versi Worker yang cocok dengan skema. Simpan ekspor D1 terenkripsi dengan retensi yang disetujui pengelola. Simpan inventaris serta salinan objek R2 secara terpisah. Pada staging, pulihkan salinan, cek jumlah pesanan dan nilai tunai, lalu cek relasi item, mutasi stok, dan objek media.

Untuk masalah aplikasi, rollback versi Worker yang kompatibel dengan skema. Untuk masalah data, hentikan perubahan, ambil ekspor keadaan terkini, tentukan selisih transaksi, dan minta persetujuan operator sebelum restore. Setelah restore, rekonsiliasi pesanan dan stok menggunakan ID pesanan, riwayat transisi, mutasi stok, dan idempotency key.

## Pilot dan rilis

Selesaikan keputusan legal, domain, pemilik operasional, metode verifikasi, retensi, ongkir dan kontak bantuan sebelum mengumpulkan data nyata. Setelah uji pengguna, periksa WCAG, waktu muat ponsel, SEO, backup/restore, dan rollback. Sambungkan tautan SID setelah pemilik proyek menyetujui rilis.

## Etalase beranda

Rilis Worker API terlebih dahulu agar `GET /api/v1/catalog/products?sort=discovery&limit=20` tersedia sebelum Worker web diperbarui. Tidak ada perubahan skema D1. Saat mengembalikan versi sebelumnya, pulihkan web lebih dulu. Pengurutan katalog biasa tetap berdasarkan waktu unggah.

Beranda menampilkan satu produk per toko per putaran, terbaru lebih dahulu di setiap putaran. Produk yang stoknya habis muncul setelah semua produk yang tersedia. Perubahan stok atau publikasi di tengah sesi dapat mengubah posisi produk. Muat ulang beranda untuk memulai dari daftar terbaru.

Untuk menyoroti sebuah toko, isi variabel opsional Worker web `FEATURED_STORE_SLUG` dengan slug toko. Sorotan muncul hanya jika ada produk toko tersebut dengan foto dan stok di 20 produk pertama. Hapus variabel untuk menonaktifkannya. Foto diambil dari katalog. Riwayat empat produk terakhir disimpan sebagai slug di sessionStorage tab pembeli dan dapat dihapus dari beranda.

## Pengantaran lokal Paninggaran

Migrasi `0005_local_delivery.sql` mengisi 15 desa menurut BPS Kabupaten Pekalongan, *Kecamatan Paninggaran Dalam Angka 2024*, tabel 3.1. Titik referensi desa berasal dari OpenAdminData (kode kecamatan 3326020) dan hanya dipakai untuk orientasi peta. Migrasi tidak mengaktifkan pengantaran otomatis untuk toko.

- Pengelola dapat membuat area dusun lewat **Admin → Wilayah**. Gunakan nama yang jelas seperti **Desa · Dusun**. Pisahkan dusun yang rutenya jauh dari area pusat desa.
- Penjual memilih area dari **Kelola toko → Toko**, lalu menentukan tarif tetap atau mengisi jarak jalan dan menit tempuh satu arah dari lokasi toko. Biaya dasar, tarif per km dan tarif per menit harus mencerminkan biaya aktual, termasuk perjalanan kembali bila diperlukan.
- Backend membulatkan biaya rute ke atas ke kelipatan Rp500. Tarif tampil saat memilih wilayah dan disalin ke pesanan. Tarif tetap yang sudah ada tetap berlaku.
- Ukur atau periksa rute motor secara lokal sebelum membuka area. Titik pengantaran opsional dipakai di detail pesanan untuk navigasi. Titik pribadi pembeli tidak dipakai untuk menghitung ongkir atau dimasukkan ke iframe peta desa.

Migrasi `0006_paninggaran_routes.sql` melengkapi 15 desa dengan kode Kemendagri dan mengimpor 73 nama dusun/dukuh dari dokumen pemetaan Paninggaran (Desember 2026). Angka kilometer dan menit mengacu pada rute berkendara yang dicatat dari pusat Lambanggelun. Penjual dapat menyalin rute referensi ke formulir tarif dan mengoreksinya. Entri tanpa jarak atau durasi yang dapat dipakai tetap dapat dikonfigurasi secara manual. Daftar merupakan cakupan dokumen, termasuk titik yang membutuhkan konfirmasi lokal. Migrasi tidak menambah jangkauan toko atau mengubah ongkir tersimpan.

### Dusun asal toko

Penjual dapat memilih dusun di Lambanggelun sebagai titik asal. Untuk zona yang memang dilalui lewat pusat desa, aktifkan **Gunakan estimasi lewat pusat Lambanggelun**. Sistem menjumlahkan jarak dan waktu dua ruas, dengan asumsi ruas dari dusun ke pusat sama dengan arah sebaliknya. Panumbangan (78 m, kurang dari semenit) memakai satu menit, dengan minimum jarak total 100 m. Simpan profil untuk menerapkan perubahan ke pesanan baru.

Untuk tujuan sedusun, rute yang lebih pendek, atau ruas tanpa data, gunakan tarif tetap atau masukkan jarak dan waktu langsung. Saat pindah lokasi, periksa ulang semua tarif manual. Pin pembeli dipakai untuk navigasi.

### Rute langsung

Di **Admin → Wilayah → Rute langsung**, pilih dusun asal dan tujuan. Periksa titik peta dan masukkan jarak jalan serta waktu perjalanan satu arah yang telah dikonfirmasi. Untuk arah sebaliknya, buat entri tersendiri jika asalnya termasuk Lambanggelun. Bila dua pengelola mengedit rute yang sama, muat ulang sebelum menyimpan perubahan terbaru.

Saat penjual menambah zona baru, formulir memakai referensi langsung yang tersedia untuk mengisi kolom jarak dan waktu. Penjual tetap menentukan tarif dan menyimpan profil. Untuk zona lama, gunakan **Pakai rute langsung** untuk menerapkan pembaruan. Menghapus referensi tidak membatalkan pengantaran atau mengubah tarif yang sudah disimpan.
