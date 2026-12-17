# PRD — Pasar Desa Lambanggelun

**Versi:** 1.0 · **Tanggal:** 17 Desember 2026 · **Status:** baseline usulan, siap menjadi acuan implementasi setelah keputusan terbuka disetujui  
**Produk:** marketplace UMKM desa · **Bahasa:** Indonesia · **Platform:** web responsif, mobile-first  
**Dokumen pasangan:** [blueprint.md](blueprint.md) (teknis), [desain.md](desain.md) (UI/UX).

## 1. Ringkasan produk

Pasar Desa (nama kerja) adalah marketplace multi-vendor lokal yang menghubungkan warga dengan usaha mikro, kecil, dan menengah Desa Lambanggelun. Produk berdiri sendiri, tetapi ditemukan dari menu Marketplace UMKM di Sistem Informasi Desa (SID), melalui tautan toko/produk yang dibagikan dan mesin pencari. Platform membantu penjual mempublikasikan produk, menerima pesanan, mengelola stok, dan mencatat penjualan tanpa harus menguasai sistem yang rumit.

**Visi:** memudahkan warga membeli dari usaha di sekitarnya dan menyediakan kanal penjualan digital yang terjangkau bagi UMKM. Jangan menyalin seluruh kompleksitas marketplace nasional. Utamakan kejelasan, kepercayaan, aksesibilitas, dan operasional lokal.

**Konteks:** SID yang ada tetap merupakan layanan independen. Integrasi pertama hanya navigasi, bukan login bersama, sinkronisasi database penduduk, atau penggunaan NIK. Domain usulan `pasar.desalambanggelun.web.id` belum diverifikasi atau dibuat. Nama produk, operator, tarif pengantaran, dan model bisnis masih dapat diputuskan pemilik proyek.

## 2. Masalah, tujuan dan ukuran keberhasilan

| Masalah | Sasaran produk | Indikator awal (target usulan, bukan hasil aktual) |
|---|---|---|
| Produk lokal sulit ditemukan | Katalog terpusat yang dapat dicari dan dibagikan | ≥90% toko aktif punya minimal satu produk terbit |
| Transaksi WA sulit dilacak | Checkout dan status pesanan tercatat | ≥95% pesanan yang dibuat melalui platform memiliki status akhir dalam periode evaluasi |
| UMKM kurang terbiasa dengan aplikasi administrasi | Dashboard sederhana dan onboarding terbimbing | ≥80% peserta uji dapat menambah produk tanpa bantuan |
| Pembeli ingin kepastian barang dan ongkir | Harga, stok, penerimaan, dan total jelas | ≥90% peserta uji mampu menyelesaikan checkout tanpa bantuan |
| Visibilitas produk di luar SID terbatas | HTML publik terindeks dan tautan WhatsApp informatif | Seluruh URL produk layak indeks tercantum di sitemap; validasi teknis sebelum rilis |

Evaluasi pilot: 5–10 penjual, 15–30 pembeli sukarela; catat penyelesaian tugas, kesalahan, komentar, rasio checkout selesai, dan alasan penolakan. Jumlah pilot adalah asumsi, bukan data UMKM sebenarnya. Tetapkan baseline analitik setelah rilis; jangan gunakan persentase tanpa penyebut dan periode yang jelas. Jangan menargetkan ranking Google yang tidak dapat dijamin.

## 3. Pengguna, peran dan batas akses

| Peran | Kebutuhan utama | Hak akses |
|---|---|---|
| Pengunjung | Cari produk, cek harga, lihat toko | Konten publik; keranjang lokal; login saat checkout |
| Pembeli | Buat pesanan, pantau, batalkan sesuai aturan, laporkan kendala | Profil dan pesanan sendiri |
| Pemilik toko | Daftar, verifikasi, kelola produk, stok, pesanan, laporan | Hanya toko yang dimilikinya |
| Pengelola marketplace | Verifikasi toko, moderasi, kategori, pengaduan, statistik | Sesuai wewenang dalam satu desa; tindakan sensitif tercatat |
| Pengelola teknis | Deploy, pemulihan, observabilitas | Akses infrastruktur terpisah, minimum privilege; bukan otomatis admin bisnis |

Satu akun dapat menjadi pembeli dan pemilik toko. MVP membatasi satu pemilik per toko dan satu toko per pemilik; model data keanggotaan disiapkan untuk multi-staf kemudian. Pengunjung dari luar desa dapat melihat katalog; pengantaran hanya wilayah yang dilayani toko. Pengambilan langsung boleh digunakan sesuai kebijakan toko. Pengelola desa/BUMDes merupakan kandidat operator, bukan penunjukan resmi.

## 4. Ruang lingkup dan prioritas

**P0:** wajib sebelum pilot; **P1:** penyempurnaan setelah pilot; **P2:** ekspansi. Fitur P1/P2 tidak boleh menghalangi rilis P0.

| ID | Prioritas | Fitur | Kriteria penerimaan ringkas |
|---|---|---|---|
| F01 | P0 | Integrasi SID dan navigasi | Tautan menuju domain resmi; tombol kembali ke SID; tidak meneruskan data pribadi |
| F02 | P0 | Beranda, katalog, kategori, pencarian | Tampil tanpa akun; filter kategori/toko, paginasi, kondisi kosong; produk tidak aktif disembunyikan |
| F03 | P0 | Detail produk dan profil toko | URL unik, foto, harga rupiah, stok, metode penerimaan, kontak publik opsional, status verifikasi |
| F04 | P0 | Autentikasi dan profil | Masuk/keluar, pemulihan akses dari provider, sesi aman, profil minimal; akses terlarang ditolak backend |
| F05 | P0 | Pendaftaran toko | Ajukan nama, deskripsi, kontak, area, metode penerimaan; status pengajuan dapat dipantau |
| F06 | P0 | Verifikasi dan moderasi | Admin menyetujui/menolak/menangguhkan dengan alasan; toko belum aktif tidak muncul publik |
| F07 | P0 | CRUD produk dan varian | Simpan draft, unggah foto, harga/stok, kategori, terbitkan, arsipkan; validasi backend |
| F08 | P0 | Keranjang | Tambah/ubah/hapus jumlah; kelompok per toko; tidak menjanjikan stok sebelum checkout |
| F09 | P0 | Checkout per toko | Login, ringkasan final, kontak/alamat sesuai metode, COD/tunai saat ambil; idempotent, stok atomik |
| F10 | P0 | Pesanan pembeli | Status, nomor pesanan, detail, pembatalan sebelum diterima, kanal bantuan |
| F11 | P0 | Pesanan penjual | Terima/tolak, siapkan, antar/siap ambil, selesai; alasan pembatalan; perubahan tidak bisa melompati state |
| F12 | P0 | Stok dan penjualan | Stok nonnegatif, riwayat perubahan, omzet tunai tercatat setelah penyelesaian |
| F13 | P0 | Dashboard pengelola | Antrean verifikasi, katalog/toko, laporan kendala, statistik agregat, log audit |
| F14 | P0 | SEO teknis | HTML SSR publik, metadata, canonical, sitemap dinamis, structured data valid, 404/410 benar |
| F15 | P0 | Notifikasi dalam aplikasi | Perubahan status pesanan dan pengajuan toko; badge belum dibaca; tanpa WA otomatis |
| F16 | P0 | Legal/trust/support | Kebijakan privasi, syarat, produk terlarang, kontak pengelola, prosedur keluhan/refund manual |
| F17 | P1 | Ulasan dan favorit | Ulasan hanya dari pesanan selesai; moderasi; tidak ada rating palsu |
| F18 | P1 | QRIS/payment gateway | Provider berizin, webhook idempotent, rekonsiliasi dan payout disetujui |
| F19 | P1 | Notifikasi eksternal | WA/email opt-in dengan provider dan template yang sesuai; tidak memblokir transaksi |
| F20 | P1 | PWA installable | Manifest, offline shell publik, update; transaksi selalu online |
| F21 | P1 | Laporan lanjutan | Ekspor CSV terbatas akses; lindungi formula injection dan data pribadi |
| F22 | P2 | Kurir/komisi/antar desa | Workflow kurir, biaya, payout, isolasi desa dan model bisnis baru |

Di luar MVP: chat internal realtime, escrow, dompet digital, pinjaman, promo bertingkat, affiliate, checkout serentak lintas toko, guest checkout, sinkronisasi kependudukan, aplikasi native, jasa booking terjadwal. Kategori jasa hanya bila dijadikan katalog informasi terpisah di fase berikutnya; jangan memasukkan jasa tanpa definisi fulfilment ke checkout barang P0.

## 5. User journeys

### 5.1 Pembeli: menemukan hingga membeli

1. Masuk dari SID, URL langsung, hasil pencarian atau tautan WhatsApp. Beranda membuka katalog tanpa login.
2. Cari nama barang/toko atau pilih kategori. Hasil memuat foto, harga, nama toko, indikasi stok.
3. Buka detail, pilih varian dan jumlah, tambah keranjang atau beli sekarang. Kontak WA penjual tersedia hanya dengan persetujuan penjual; percakapan bukan transaksi tercatat.
4. Keranjang dikelompokkan per toko. Pilih satu toko untuk checkout; kelompok lain tetap tersimpan.
5. Masuk jika belum masuk, lalu kembali ke keranjang/checkout. Isi nama penerima dan telepon; alamat hanya jika antar.
6. Pilih ambil sendiri atau antar sesuai layanan toko, lihat biaya pasti dan total. Pembayaran hanya tunai saat barang diterima/diambil pada P0.
7. Klik Buat pesanan sekali; jika jaringan terputus, sistem memeriksa hasil berdasarkan idempotency key. Tampilkan nomor dan status hanya setelah server mengonfirmasi.
8. Penjual menerima atau menolak. Pembeli dapat membatalkan sebelum diterima. Status diperbarui; bantuan tersedia jika ada kendala.
9. Setelah selesai, pembeli dapat melihat riwayat. Rating/ulasan ditambahkan pada P1.

### 5.2 Penjual: onboarding hingga penjualan

1. Masuk, pilih Mulai berjualan, lengkapi profil usaha, kategori, lokasi publik tingkat dusun/desa atau lokasi toko yang disetujui, kontak publik opsional dan metode penerimaan.
2. Kirim pengajuan; tampilkan `Menunggu verifikasi`. Pengelola mengecek keberadaan usaha secara proporsional (misalnya konfirmasi lapangan). Tidak meminta KTP/NIK melalui aplikasi P0.
3. Pengajuan dapat disetujui atau dikembalikan/ditolak dengan alasan yang dapat diperbaiki. Penjual dapat mengajukan ulang.
4. Isi produk: foto, nama, kategori, harga, stok, satu varian default atau beberapa varian, deskripsi, status draft/terbit. Pratinjau sebelum terbit.
5. Terima notifikasi pesanan baru di dashboard. Terima/tolak, siapkan, tandai siap diambil/dalam pengantaran, lalu selesai ketika pembayaran tunai benar-benar diterima dan barang diserahkan.
6. Pantau stok dan penjualan; pencatatan offline hanya melalui penyesuaian stok dengan alasan, bukan pesanan fiktif.

### 5.3 Pengelola

Masuk dengan akun khusus, review antrean verifikasi, periksa profil, putuskan dengan alasan, moderasi produk yang melanggar, tangani laporan, dan lihat ringkasan agregat. Jika toko ditangguhkan: hentikan penjualan baru dan sembunyikan katalog; pesanan aktif tetap dapat diselesaikan/dibatalkan melalui alur terbatas dan bantuan pengelola. Jangan melakukan hapus permanen pada catatan transaksi.

## 6. Aturan bisnis

### 6.1 Toko, katalog dan stok

- Status toko: `pending`, `active`, `rejected`, `suspended`. Hanya `active` dapat menerima pesanan baru; perubahan status tercatat. Verifikasi berarti usaha telah diperiksa menurut prosedur pengelola, bukan jaminan mutu produk.
- Status produk: `draft`, `published`, `archived`; moderasi dapat menetapkan `blocked`. Publik hanya `published` milik toko `active`. Produk habis masih dapat tampil dengan label habis, tanpa tombol beli aktif. Arsip/hapus tidak menghilangkan snapshot pesanan.
- Varian: produk selalu memiliki minimal satu varian saat terbit; harga/stok per varian, integer rupiah dan kuantitas bulat. Harga positif; stok ≥0. Batas usulan: 5 foto, 20 varian/produk, 99 unit per baris, 10 baris berbeda per checkout (sesuaikan setelah load test).
- Stok tersedia dikurangi secara atomik saat pesanan dibuat (reservasi efektif). Jika ditolak, dibatalkan sah, atau kedaluwarsa, stok dikembalikan tepat sekali. Stok tidak dikurangi lagi saat pesanan selesai. Penyesuaian manual hanya pada stok tersedia.
- MVP barang siap jual; produk pre-order, berat variabel dan stok pecahan belum didukung. Jangan tampilkan layanan yang belum bisa dilaksanakan.

### 6.2 Pengiriman, harga dan pembayaran

- Toko memilih pickup, delivery lokal atau keduanya. Ongkos antar flat per area yang dikonfigurasi toko/pengelola; pickup Rp0. Jika alamat di luar layanan, pilihan antar dinonaktifkan dengan penjelasan.
- Total = Σ (harga unit final × jumlah) + ongkir; tanpa komisi, biaya layanan atau diskon di P0 (asumsi bisnis yang perlu disahkan). Harga/ongkir dihitung ulang di backend; jika berubah sejak review, minta konfirmasi baru, jangan diam-diam mengubah total.
- Status pembayaran P0: `unpaid`, `paid`, `void`; metode `cash_on_delivery` atau `cash_on_pickup`. Tidak menyimpan kartu, menampung dana atau menjanjikan payout. Penjual menandai penerimaan tunai bersama penyelesaian; pengelola dapat menangani sengketa sesuai prosedur, tidak mengubah ledger sembarangan.
- Harga, nama barang/varian, nama toko, ongkir, kontak dan alamat yang diperlukan disnapshot pada pesanan. Ubah alamat hanya melalui prosedur bantuan/cancel-reorder sebelum diproses, tidak mengubah histori tanpa audit.

### 6.3 State machine pesanan

| Dari | Aksi | Ke | Pelaku | Syarat/efek |
|---|---|---|---|---|
| — | Buat pesanan | pending | Pembeli | Quote valid, stok dikurangi, pembayaran unpaid |
| pending | Terima | accepted | Penjual | Belum kedaluwarsa; tanpa pengurangan stok ulang |
| pending | Tolak | rejected | Penjual | Alasan; stok kembali, pembayaran void |
| pending | Batal | cancelled | Pembeli | Stok kembali, pembayaran void |
| pending | Kedaluwarsa | expired | Sistem | Melewati tenggat, stok kembali, pembayaran void |
| accepted | Siapkan | preparing | Penjual | Status valid |
| accepted/preparing | Batal pengecualian | cancelled | Penjual/pengelola | Alasan, pemberitahuan; stok kembali jika belum serah barang |
| preparing | Siap diambil | ready_for_pickup | Penjual | Pickup saja |
| preparing | Diantar | out_for_delivery | Penjual | Delivery saja |
| ready_for_pickup/out_for_delivery | Selesaikan | completed | Penjual | Konfirmasi barang diserahkan dan tunai diterima; paid |

Status terminal: `completed`, `rejected`, `cancelled`, `expired`. Tidak dapat dibuka ulang secara otomatis. Sengketa setelah serah terima dicatat sebagai kasus terpisah; refund manual dengan bukti dan catatan koreksi, tidak menulis ulang transaksi. Tenggat konfirmasi P0 usulan 24 jam, tampil eksplisit pada UI dan dapat ditentukan sebelum pilot. Jika scheduler terlambat, aksi accept tetap memeriksa deadline server.

### 6.4 Notifikasi dan bantuan

Notifikasi in-app untuk toko baru, order baru, perubahan status penting, penolakan/pembatalan, dan moderasi. Polling hemat hanya saat halaman aktif, refresh manual tersedia. Tidak mengirim notifikasi otomatis ke nomor pribadi tanpa dasar/persetujuan. Tampilkan kanal bantuan pengelola dan nomor pesanan yang dapat disalin. Sediakan laporan produk/toko/pesanan; anti-spam dan log resolusi.

## 7. SEO dan distribusi

Halaman beranda, kategori, toko, dan detail produk mempunyai HTML SSR berisi konten nyata, metadata unik, canonical, URL stabil, OG untuk share, tautan HTML yang dapat diikuti, serta sitemap XML yang diperbarui dari DB. Halaman info/panduan statis. Search internal, keranjang, checkout, akun, dashboard tidak diindeks; akses data privat tetap melalui autentikasi, bukan robots.txt. Jangan membuat halaman lokasi/keyword kosong. Structured data Product/Offer dari data nyata, BreadcrumbList dan Organization sesuai konteks; jangan memalsukan rating atau klaim verifikasi. Link SID menuju marketplace dan link balik yang jelas. Tidak menjamin rich result atau ranking.

## 8. Kebutuhan nonfungsional

| ID | Kebutuhan | Kriteria uji/rilis |
|---|---|---|
| N01 | Mobile-first | Lulus tugas inti di viewport 360–430 px dan desktop; tidak scroll horizontal |
| N02 | Performa | Target p75 CWV LCP ≤2,5 s, INP ≤200 ms, CLS ≤0,1 setelah data lapangan tersedia; lab mobile jaringan terbatas sebelum pilot |
| N03 | Aksesibilitas | Target WCAG 2.2 AA; keyboard, fokus, label, status nonwarna; uji pembaca layar |
| N04 | Keamanan | Auth server-side, RBAC/ownership, query bind, CSRF, rate limit, upload safety, secrets; tidak ada isu kritis/tinggi terbuka |
| N05 | Integritas | Uji concurrent checkout, idempotency, stok kembali sekali, transisi ilegal, harga berubah; seluruhnya lulus |
| N06 | Privasi | Data minimal, disclosure, hak akses/koreksi, retensi dan penghapusan yang disetujui operator; tidak menyalin data penduduk |
| N07 | Operasional | Staging terpisah, monitoring error/CPU/DB/storage, runbook backup-restore yang diuji, rollback code |
| N08 | Biaya | Target free tier untuk pilot bila benchmark lolos; periksa kuota akun bersama dan biaya auth/media, jangan mengorbankan keamanan |
| N09 | Reliability | Target internal ≥99,5% ketersediaan bulanan setelah pilot; bukan SLA provider; penanganan quota/error dengan status yang jujur |

## 9. Analitik yang proporsional

Event agregat: `catalog_view`, `product_view`, `cart_add`, `checkout_start`, `order_created`, `order_completed`, `seller_application_submitted`, `product_published`. Hitung funnel per periode, bukan menyimpan alamat/telepon di analytics. Metrik bisnis: toko aktif, produk aktif, pesanan selesai, omzet tunai terkonfirmasi (tidak termasuk cancelled), median waktu konfirmasi, laporan masalah. Operator melihat agregat; seller melihat tokonya sendiri. Jangan mengirim PII ke analytics pihak ketiga tanpa evaluasi.

## 10. Rencana implementasi berbasis milestone (tanpa jadwal)

- M0 — spike stack: deploy staging Astro SSR → service binding → Rust → D1; R2, auth, build WASM, uji kuota/CPU, SSR raw HTML.
- M1 — fondasi: skema migrasi, seed fiktif, RBAC/session, design tokens, CI, log redaksi.
- M2 — katalog: onboarding toko, admin review, CRUD produk, upload, SSR katalog, search, sitemap.
- M3 — transaksi: keranjang, quote, checkout atomik, state machine, expiry, notifikasi, dashboard pesanan.
- M4 — operasional: laporan, support, kebijakan, audit, backup restore, keamanan, load/accessibility/SEO test.
- M5 — pilot dan rilis: uji pengguna, perbaikan, checklist go-live, domain dan tautan SID setelah disetujui.
- P1/P2 hanya setelah evaluasi M5; pembayaran digital memiliki persyaratan produk dan keamanan tersendiri.

## 11. Definition of Done P0

- [ ] Semua F01–F16 dapat digunakan end-to-end dengan data uji dan tidak ada P1 palsu/dekoratif.
- [ ] Dua penjual tidak dapat membaca atau mengubah data privat satu sama lain; pembeli tidak dapat membuka pesanan orang lain.
- [ ] Dua pembeli berebut stok terakhir: tepat satu pesanan berhasil; retry tidak membuat duplikat.
- [ ] Pembatalan/tolak/expiry mengembalikan stok tepat satu kali; total final tidak dimanipulasi frontend.
- [ ] Seller suspended tidak menerima pesanan baru; akses pesanan lama ditangani aman.
- [ ] Raw HTML produk dapat dibaca tanpa JS, sitemap/metadata benar, private pages terlindungi.
- [ ] Uji mobile, jaringan lambat, error, empty state, loading, refresh, keyboard lulus.
- [ ] Kebijakan, kontak bantuan, role operator, metode verifikasi dan tarif layanan disetujui.
- [ ] Backup-restore staging dan rollback code diuji; secrets dan data produksi tidak masuk repo.
- [ ] Kuota/CPU dan biaya akun diuji; keputusan free/paid tercatat sebelum pilot publik.

## 12. Keputusan terbuka (jangan dianggap sudah disetujui)

| Keputusan | Default usulan | Kapan dikunci |
|---|---|---|
| Branding/domain | Pasar Desa Lambanggelun, `pasar.desalambanggelun.web.id` | Sebelum go-live |
| Operator dan legal | Desa/BUMDes atau pengelola yang ditunjuk | Sebelum onboarding riil |
| Autentikasi | Managed identity; Google + email link bila provider mendukung | M0 setelah spike UX dan biaya |
| Area dan ongkir | Pickup dan flat per area | Sebelum pilot |
| Tenggat konfirmasi | 24 jam | Sebelum pilot |
| Komisi | Rp0 pada P0 | Sebelum publikasi syarat |
| Retensi / pengaduan | Kebijakan operator yang sah, minimasi PII | Sebelum data nyata |
| Integrasi SID | Tautan saja, tanpa SSO | P0; perubahan perlu ADR |
| Multi-desa | Satu desa aktif, `village_id` pada entitas utama | P0; ekspansi P2 |

Tidak ada deployment, pembuatan akun, perubahan SID, atau transaksi nyata yang dilakukan oleh penyusunan dokumen ini.
