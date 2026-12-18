# Validasi staging — 18 Desember 2026

## Cakupan dan lingkungan

Pengujian dilakukan pada Marketplace UMKM Lambanggelun, bukan SID. Semua data uji diberi penanda TES STAGING; tidak ada pembayaran, pengiriman barang, atau komunikasi konsumen sungguhan. Cloudflare Access tetap privat. Main dan production tidak diubah.

- Build yang diuji: `ffc6afe7824db79dbdc4383575b573f64820a60d`. [CI 50245198728](https://github.com/khoirulzz/umkm-desa/actions/runs/50245198728) hijau: Rust fmt/test/Clippy WASM, npm check/build, 54 rute kontrak API, runtime dan Chromium, 120 pemeriksaan visual (40 kondisi × 360/768/1440).
- Web/API staging aktif: versi Cloudflare `f57b9c83-313d-4814-b4fb-164b08a65ec9` / `27f9b25a-634d-4e22-ba63-e38bec0249eb`. Uji browser sesungguhnya pada 16.40–17.22 WIB.
- Rehearsal backup restore D1 dan R2 dengan data sintetis serta rollback API sebelumnya lulus. Ini bukan backup seluruh data staging.

## Hasil uji alur nyata staging

| Pemeriksaan | Hasil |
|---|---|
| Cloudflare Access, login email-link Firebase | Lulus; tiga identitas QA terpisah dan logout/relogin diamati |
| Pembeli mengakses halaman pengelola/penjual | Akses admin ditolak; jalur edit produk diarahkan ke pengajuan toko |
| Pengajuan toko tiga langkah | Toko pending; lokasi dummy, pickup, ongkir Rp3.000 |
| Review pengelola | Persetujuan berhasil, toko aktif, riwayat dan log audit; role admin QA dicabut, akses kembali ditolak |
| Draf produk dan foto | PNG 600×600 diunggah; foto pemilik dan katalog berhasil dimuat lewat API same-origin; URL publik paket JPEG |
| Katalog dan keranjang | Produk Rp8.000, dua unit Rp16.000; foto dan stok tampil |
| Quote checkout | 2 unit pickup Rp16.000; delivery Rp19.000; penggantian fulfillment menghitung ulang |
| Pickup dan pembayaran tunai simulasi | Pending → accepted → preparing → ready_for_pickup → completed; paid Rp16.000 |
| COD dan pembatalan | 1 unit + ongkir Rp3.000 = Rp11.000; cancelled dengan payment void |
| Rekonsiliasi | Stok awal 5; -2, -1, +1 release tepat sekali; stok akhir 3; omzet tunai Rp16.000; foreign_key_check 0 |
| Notifikasi | Persetujuan toko dan pembatalan; membuka notifikasi menuju pesanan yang benar |
| Pengaduan | Laporan dummy diterima dan tersimpan terbuka; proses penyelesaian oleh admin belum diuji nyata |
| Isolasi | Penjual yang membuka halaman detail pesanan buyer ditolak tanpa menampilkan data |
| Arsip produk | Produk diarsipkan dan hilang dari katalog; endpoint foto publik mengembalikan NOT_FOUND |

## Temuan tampilan

Saat uji nyata: label keputusan `approve` dan alasan stok `cancelled` masih berbahasa Inggris; halaman error di workspace memiliki dua H1. Perbaikan pada branch ini berupa lokalisasi tindakan/riwayat stok, satu heading utama pada error, dan assertion regresi.

## Telemetri Rust, versi aktif

Cloudflare Workers staging, jendela 16.35–17.24 WIB: 253 fetch berpasangan CPU/wall, CPU p50/p95 2/9 ms, wall p50/p95 275/825 ms, tanpa HTTP 5xx. 6 HTTP 401 pemeriksaan sesi, 1 HTTP 404 media, 6 canceled tanpa status. Ini bukan load test; sampel per alur terbatas.

| Alur | Sampel | CPU | Wall |
|---|---:|---:|---:|
| Katalog | 6 | p95 7 ms | p95 154 ms |
| Firebase auth | 5 | p95 9 ms | p95 523 ms |
| Buat pesanan | 2 | 9–10 ms | 1.101–1.103 ms |
| Unggah PNG 600×600 | 1 | 83 ms | 1.228 ms |
| Publish | 1 | 13 ms | 2.151 ms |
| Cron | 5 | p95 7 ms | p95 476 ms |

Interpretasi: komputasi Rust ringan pada sebagian besar rute. Waktu total lebih banyak pada D1/R2/Identity. Query katalog masih memakai temporary B-tree GROUP BY/ORDER BY dan subquery foto ganda. Notifikasi menyumbang 79/253 fetch. CPU unggah 83 ms melebihi nominal 10 ms Free; satu keberhasilan bukan bukti kapasitas maupun plan Paid. Tier billing belum terverifikasi (API subscriptions ditolak). Lakukan baseline ukuran gambar maksimum, ukur langkah D1/R2 dan pertimbangkan Images binding hanya setelah verifikasi plan/kuota; tetap sanitasi, jangan simpan/layani raw upload sebagai fallback.

## Gate tersisa

- Google Sign-in pada Firebase staging: email dukungan dan konfigurasi provider belum disetujui/teruji. Email-link Spark memiliki batas 5 per hari; lima link uji terkirim pada hari ini.
- Moderasi produk via admin dan resolusi pengaduan nyata, penolakan/suspensi, retry jaringan, browser fisik/Safari, aksesibilitas menyeluruh serta load test masih diperlukan. Pengujian otomatis mencakup sebagian alur negatif ini.
- Periksa dependensi Astro/SVGO (`npm audit`: 6 moderate; tidak ada high/critical), retensi sesi/idempotensi, redaksi query autentikasi/log; tidak melakukan downgrade paksa.
- Namakan pengelola dan kanal bantuan; sepakati privasi, ketentuan, retensi data, wilayah layanan dan ongkir. P0 tidak memerlukan gateway pembayaran online.
- Jangan merge ke main/mengubah SID/production sampai gate rilis disetujui.

**Kesimpulan:** alur inti telah lulus di staging, tetapi belum dinyatakan siap go-live.
