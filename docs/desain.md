# desain.md — UI/UX Pasar Desa Lambanggelun

**Versi:** 1.0 · **Tanggal:** 17 Desember 2026 · **Status:** design brief dan spesifikasi UI, belum berupa mockup visual final  
**Acuan:** [PRD.md](PRD.md), [blueprint.md](blueprint.md). Semua nama usaha, harga, contoh alamat dan angka di wireframe bersifat fiktif. Brand kerja dapat diganti tanpa mengubah sistem.

## 1. Arah desain

**Local commerce, not a government portal.** Marketplace harus terasa seperti pasar lokal yang sudah didigitalisasi: dekat, terpercaya, sederhana, tidak kaku. Bukan salinan Shopee, bukan dashboard SID yang dipindahkan ke halaman publik, bukan template SaaS generik. Mobile adalah pengalaman utama; desktop harus dirancang khusus, bukan sekadar tampilan mobile yang diperlebar.

Karakter visual: editorial-commerce, hangat namun profesional; ruang putih cukup, warna hijau digunakan untuk fungsi dan identitas, foto produk asli menjadi fokus. Bahasa Indonesia sehari-hari yang jelas dan sopan. Prioritaskan pengguna ponsel Android dengan layar kecil, jaringan tidak stabil, dan pengalaman digital yang beragam.

Prinsip:

1. Tampilkan katalog sebelum meminta akun. Beranda bukan halaman promosi panjang.
2. Harga, ketersediaan, nama toko dan opsi penerimaan mudah terlihat. Jangan menyembunyikan ongkir hingga akhir.
3. Maksimal satu tindakan primer yang dominan per area tugas; hindari banner berlebihan, pop-up login saat masuk, dark patterns dan urgency palsu.
4. Status pesanan harus mudah dipahami tanpa mengetahui istilah teknis. Gunakan label + ikon, bukan warna saja.
5. Antarmuka penjual fokus pada pekerjaan hari ini: pesanan yang perlu tindakan, tambah produk, stok menipis. Admin fokus pada review dan pengecualian.
6. Seluruh komponen memiliki loading, empty, error, success, disabled, keyboard focus dan offline state bila relevan. Tidak ada tombol dekoratif berpura-pura berfungsi.

## 2. Brand dan design tokens

Nama kerja **Pasar Desa.** dengan sublabel `Lambanggelun`. Logo usulan: wordmark sederhana + simbol toko/teras lokal yang mudah terbaca di favicon 16 px. Jangan menggunakan lambang desa resmi tanpa izin. Nama dan logo final belum ditentukan.

### 2.1 Palet warna

| Token | Hex | Penggunaan |
|---|---|---|
| `--color-primary` | `#245B43` | CTA primer, link aktif, brand |
| `--color-primary-hover` | `#1C4835` | Hover/pressed |
| `--color-primary-soft` | `#E6F1EA` | Background status/selection |
| `--color-bg` | `#FAF9F6` | Canvas hangat |
| `--color-surface` | `#FFFFFF` | Kartu, form, sheet |
| `--color-surface-subtle` | `#F1F0EB` | Area sekundar, skeleton |
| `--color-text` | `#202722` | Judul dan body |
| `--color-muted` | `#59645C` | Metadata / helper |
| `--color-border` | `#DADFD8` | Divider, border noninteraktif |
| `--color-control-border` | `#7C8A80` | Border input/control bila perlu |
| `--color-accent` | `#B76B2B` | Aksen editorial terbatas |
| `--color-success` | `#21613D` | Berhasil/tersedia |
| `--color-warning` | `#855312` | Perlu tindakan/menunggu |
| `--color-danger` | `#A52D32` | Gagal/batal/destruktif |
| `--color-focus` | `#285C9E` | Focus visible |

Gunakan primary dengan teks putih, bukan teks hijau muda pada putih. Warna accent bukan warna teks kecil default. Contrast setiap pasangan harus diverifikasi pada implementasi WCAG AA; token di atas usulan, bukan sertifikasi otomatis. Light mode dahulu; dark mode P1 jika kebutuhan nyata.

### 2.2 Tipografi

Gunakan `Plus Jakarta Sans` self-hosted subset Latin jika lisensi dan ukuran mendukung, fallback `system-ui, sans-serif`; maksimal dua file font yang diperlukan, `font-display: swap`. Jangan mengunduh banyak bobot. Judul 600–700, body 400–500. Rupiah dan statistik tabular numerals bila tersedia.

| Peran | Mobile | Desktop |
|---|---|---|
| Display editorial | 28/34 px, 700 | 40/48 px, 700 |
| H1 halaman | 24/30 px, 700 | 32/40 px, 700 |
| H2 section | 20/26 px, 650 | 24/32 px, 650 |
| H3 card/heading | 16/22 px, 600 | 18/24 px, 600 |
| Body | 16/24 px | 16/24 px |
| Label | 14/20 px, 500 | 14/20 px, 500 |
| Caption | 12/17 px | 13/18 px |
| Harga kartu | 16/22 px, 700 | 18/24 px, 700 |
| Harga detail | 28/34 px, 700 | 32/40 px, 700 |

Hindari huruf terlalu kecil dan font condensed/pixel untuk fungsi transaksi. Jangan truncation harga, nama tindakan, total dan error. Judul produk dalam kartu boleh maksimal dua baris dengan detail penuh di halaman produk.

### 2.3 Spacing, bentuk, ikon dan motion

- Skala 4, 8, 12, 16, 20, 24, 32, 40, 48, 64 px. Mobile gutter 16 px (12 pada 320 px jika perlu), desktop 24–32 px, max container 1200–1280 px.
- Radius: input 10 px, button 10–12 px, card 12 px, sheet 20 px atas. Jangan setiap container berbentuk pill. Shadow minimal pada sticky bar/menu; card katalog cukup border tipis atau surface berbeda.
- Touch target minimal 44×44 px untuk tindakan penting; target desktop masih nyaman. Input tinggi 48 px, tombol primer 48–52 px. Space antar kontrol minimal 8 px.
- Ikon Lucide outline 20/24 px dengan stroke konsisten; label tetap tampil untuk fungsi utama. Ikon kategori bukan emoji acak. Logo dan ilustrasi dibuat khusus bila diperlukan.
- Motion 120–220 ms untuk hover, sheet, perubahan tombol; 250 ms maksimum untuk transisi biasa. Gunakan opacity/transform, tidak ada parallax besar, bounce terus-menerus atau hero animation berat. Hormati `prefers-reduced-motion`. Tampilkan feedback aksi segera, bukan menunggu animasi.

## 3. Information architecture

```text
SID → Pasar Desa (public storefront)
  /                         Beranda
  /produk                   Semua produk
  /kategori/[slug]          Kategori
  /cari?q=                  Pencarian
  /produk/[slug]            Detail produk
  /toko                     Daftar UMKM aktif
  /toko/[slug]              Profil UMKM
  /keranjang                Keranjang per toko
  /checkout                 Checkout satu toko (login)
  /masuk                    Login
  /akun                     Profil & pilihan mulai berjualan
  /akun/pesanan             Riwayat pesanan
  /akun/pesanan/[id]        Detail dan tracking
  /akun/notifikasi          Inbox
  /akun/pengajuan-toko      Onboarding/status
  /jual                     Beranda seller
  /jual/produk              Daftar produk
  /jual/produk/baru         Tambah produk
  /jual/produk/[id]         Edit produk
  /jual/pesanan             Antrean pesanan
  /jual/pesanan/[id]        Detail tindakan
  /jual/toko                Profil, layanan, tarif area
  /jual/laporan             Ringkasan penjualan
  /admin                    Overview pengelola
  /admin/verifikasi         Review UMKM
  /admin/toko               Moderasi toko
  /admin/produk             Moderasi produk
  /admin/kategori           Kategori
  /admin/wilayah            Wilayah layanan
  /admin/laporan            Pengaduan
  /admin/audit              Audit terbatas
  /tentang /panduan /privasi /ketentuan /bantuan
```

Route detail privat harus terotorisasi dari server, tidak cukup tersembunyi dari menu. Route admin tambahan bisa dikelompokkan dalam satu layout. Sitemap publik hanya route yang memenuhi kriteria indeks blueprint.

## 4. Navigasi dan responsive layout

### 4.1 Storefront

Mobile header: wordmark kiri, ikon notifikasi bila masuk, keranjang dengan jumlah (bukan total uang). Search field di bawah header pada beranda/katalog. Bottom navigation 5 tujuan: **Beranda, Kategori, Toko, Pesanan, Akun**. Toko membuka daftar UMKM melalui `/toko` dengan pencarian, store cards, dan paginasi; bukan dashboard penjual. Keranjang selalu mudah dijangkau dari header. Link kembali SID di menu/akun/footer dan konteks landing, tidak mengganggu checkout.

Detail produk, checkout dan form panjang boleh menyembunyikan bottom nav untuk memberi ruang sticky action; back button jelas. Pertahankan safe-area inset dan padding konten agar tidak tertutup sticky bar. Browser back tetap bekerja, scroll catalog dan filter dipertahankan lewat URL/state yang sesuai. Jangan memaksa navigasi gesture.

Desktop: header logo, search lebar, Kategori/Toko, akun dan keranjang. Tidak ada bottom nav. Content grid dengan filter sidebar 220–240 px untuk listing. Checkout dua kolom (form dan ringkasan sticky). Detail produk gallery 45–50% dan info pembelian di kanan. Footer navigasi, bantuan, kebijakan dan SID.

### 4.2 Seller dan admin

Seller mobile: nav **Beranda, Produk, Pesanan, Laporan, Toko**, label jelas. Desktop sidebar 220–240 px; topbar judul, notifikasi dan switch kembali belanja. Admin memakai sidebar pada desktop dan drawer pada mobile; daftar review dapat dibaca sebagai kartu di mobile, tabel di desktop. Jangan menggunakan bottom nav marketplace untuk admin. Role switch hanya untuk role yang sah, tidak mengubah authorization backend.

### 4.3 Breakpoints

| Lebar | Katalog | Layout lain |
|---|---|---|
| 320–479 px | 2 kolom dengan gutter kecil, kartu minimum nyaman; 1 jika zoom/ruang tidak cukup | Bottom nav; filter sheet |
| 480–767 px | 2–3 kolom | Layout mobile diperlebar |
| 768–1023 px | 3 kolom | Tablet nav, form max-width |
| ≥1024 px | 4 kolom katalog umum, 3–4 dengan sidebar | Desktop header/sidebar, detail dua kolom |
| ≥1440 px | Max-width tetap | Jangan stretch teks berlebihan |

Uji 320, 360, 390, 430, 768, 1024, 1440 px, zoom 200%, keyboard mobile terbuka, safe area dan landscape. Breakpoint dipilih berdasarkan konten, bukan jenis device.

## 5. Spesifikasi layar publik

### 5.1 Beranda

Urutan mobile: header → pencarian → konteks lokasi (Lambanggelun; tidak meminta GPS) → hero ringkas → kategori → produk pilihan/terbaru → toko lokal → panduan/bantuan → footer. Desktop boleh menyusun hero editorial + panel kategori atau banner kecil, tetap utamakan katalog above the fold.

```text
┌──────────────────────────────┐
│ Pasar Desa.     ♧   Keranjang│
│ Lambanggelun                 │
│ [ Cari produk atau UMKM ... ]│
│ Belanja lokal di Lambanggelun│
│ ┌──────────────────────────┐ │
│ │ Belanja dekat,            │ │
│ │ dukung usaha lokal.       │ │
│ │ [Jelajahi produk]  foto   │ │
│ └──────────────────────────┘ │
│ [Makanan] [Minuman] [Sembako]│
│ [Pertanian] [Fashion] [Lain] │
│ Produk terbaru    Lihat semua│
│ ┌───────────┐ ┌───────────┐ │
│ │ foto      │ │ foto      │ │
│ │ Keripik   │ │ Kopi      │ │
│ │ Rp8.000   │ │ Rp15.000  │ │
│ │ Dapur Siti│ │ Kopi Desa │ │
│ └───────────┘ └───────────┘ │
│ Toko di sekitar kita         │
│ Beranda Kategori Toko Order Akun│
└──────────────────────────────┘
```

Hero max sekitar 140–180 px mobile, satu gambar editorial nyata bila tersedia; jika belum ada foto berkualitas gunakan tipografi dan warna bersih tanpa ilustrasi AI generik. Jangan menyebut "terlaris" jika data tidak mendukung; default section `Produk terbaru`. Kurasi manual dapat ditambahkan bila ada peran yang mengelolanya. Kategori berasal dari DB aktif. Tampilkan empty state jujur jika belum ada penjual, bukan katalog palsu di production.

### 5.2 Product card / listing

Foto ratio 4:3 atau 1:1 konsisten (pilih 1:1 untuk grid P0), object-fit cover, background neutral, jangan crop wajah/logo penting jika foto tidak cocok. Kartu: foto, nama max dua baris, harga/`Mulai Rp...` untuk varian, nama toko, status habis atau lokasi ringkas bila relevan. Ikon quick-add hanya untuk produk satu varian aktif; produk multi-varian membuka detail. P0 tanpa bintang/rating, diskon palsu, jumlah terjual fiktif. Nama/harga adalah HTML semantic link/teks SSR.

Listing: breadcrumb desktop, heading hasil, total bila murah dihitung, filter kategori/toko/sort, chips aktif yang dapat dihapus. Mobile filter bottom sheet dengan reset dan apply; desktop sidebar. Search debounce 250–400 ms jika suggestions dipakai, cancel request lama, hasil final dapat diakses via URL. Tidak menampilkan saran tanpa data. Paginasi tombol `Muat lagi` dengan tautan HTML navigasi untuk kategori indexable (server page/cursor strategi stabil); hindari infinite scroll-only. Empty: `Belum ada produk yang cocok` + reset filter. Error: `Produk belum bisa dimuat` + coba lagi. Sold-out masih boleh terlihat dengan label dan CTA nonaktif.

### 5.3 Detail produk

```text
[ Kembali ]       [ Bagikan ] [Keranjang]
[ GALERI FOTO 1:1, swipe + thumbnail ]
Rp8.000
Keripik Singkong Original 250 g
Stok tersedia • varian Original
[ Pilih varian ]     [ −  1  + ]
----------------------------------------
[Logo toko] Dapur Bu Siti
UMKM terverifikasi           [Lihat toko]
----------------------------------------
Penerimaan barang
• Antar lokal — cek area saat checkout
• Ambil sendiri di toko
Deskripsi
[Konten nyata dari penjual]
[Bantuan / Laporkan produk]
----------------------------------------
[WA jika diizinkan] [Keranjang] [Beli sekarang]
```

Galeri: swipe tidak satu-satunya cara; thumbnail/button accessible, alt sesuai gambar, ukuran reserved agar CLS rendah. Harga dan status berubah sesuai varian; quantity disabled bila habis. `Beli sekarang` langsung mengarah checkout untuk item/toko itu tanpa menghapus keranjang lain. `Tambah keranjang` memberi feedback in-app dan CTA `Lihat keranjang`, tidak membuka popup berlebihan. Share via Web Share API jika ada, fallback copy canonical URL. WA hanya jika kontak publik diizinkan, label `Hubungi penjual`; jangan mengklaim order tercatat dari WA. Harga final selalu divalidasi kembali. Produk blocked/archived tidak memperlihatkan detail publik sensitif; tampil 404/410 sesuai blueprint.

### 5.4 Daftar dan profil toko

Daftar `/toko`: heading `Toko UMKM`, pencarian nama, store card, paginasi, empty/error state; hanya toko aktif. Profil `/toko/[slug]`: cover opsional; foto/logo, nama, status verifikasi, deskripsi singkat, lokasi publik yang disetujui, opsi penerimaan, kontak publik opsional, semua produk toko. Badge `UMKM terverifikasi` disertai penjelasan bukan jaminan kualitas. Jangan mengungkap alamat rumah pribadi tanpa persetujuan. Belum ada produk: `Toko ini belum memiliki produk yang tersedia.` Seller yang suspended tidak muncul publik. Link kembali kategori/storefront.

## 6. Pembeli: cart, login, checkout, pesanan

### 6.1 Keranjang

Daftar per toko, item dengan thumbnail, varian, harga indikatif, stepper quantity dan hapus. Ringkasan subtotal per toko dan tombol `Checkout toko ini` — jangan tampil tombol checkout lintas toko yang tidak didukung. Cart menyimpan variant ID/qty lokal, server revalidasi ketika halaman dibuka. Stok/harga berubah → label dan minta review; item unavailable tetap terlihat agar pengguna dapat menghapusnya. Cart tidak menyimpan alamat/token. Empty state: `Keranjangmu masih kosong` + `Cari produk`.

### 6.2 Login dan profil

Jangan tampil login modal saat pengunjung tiba. Ketika checkout: halaman/sheet ringan yang menjelaskan `Masuk agar pesananmu bisa dilacak.` Provider pilihan yang disahkan (Google dan email link usulan). Kembali ke route aman yang sebelumnya dituju; whitelist internal return URL, cegah open redirect. Form nama/telepon diminta hanya ketika dibutuhkan. Tampilkan pending link/OTP, resend hanya jika provider mendukung dan cooldown, error tidak membocorkan apakah akun tertentu ada. Login bukan login SID. Akses penjual melalui menu `Mulai berjualan`/`Kelola toko`. Recovery provider harus jelas; jangan hadirkan login alternatif palsu.

### 6.3 Checkout

Satu halaman berurutan, bukan wizard 5 langkah. Review produk dan metode penerimaan, kontak, alamat kondisional, ringkasan biaya dan tombol final. Pada mobile letakkan ringkasan lengkap sebelum sticky total/CTA; keyboard tidak tertutup. Pada desktop sticky summary kanan. Tidak perlu field NIK, kode pos panjang, tanggal lahir, atau data yang tidak digunakan. Alamat: pilih area + detail rumah/patokan; pickup tidak meminta alamat. Nama dan nomor HP dibutuhkan untuk kontak fulfilment. Input `tel` dan autofill sesuai semantik. Ongkir server, bukan nilai hardcode.

```text
Checkout — Dapur Bu Siti
[2 × Keripik Original]        Rp16.000

Terima pesanan
( ) Ambil sendiri di toko     Gratis
(•) Antar ke rumah             Rp3.000
[ Area layanan ▼ ]
[ Nama penerima ]
[ Nomor HP ]
[ Alamat dan patokan ]

Pembayaran
Tunai saat barang diterima (COD)

Subtotal                       Rp16.000
Ongkos antar                    Rp3.000
Total                          Rp19.000
[ Buat pesanan · Rp19.000 ]
Pesanan menunggu konfirmasi toko.
```

Nilai contoh fiktif. Saat pickup ubah label menjadi `Bayar tunai saat pengambilan`; tampil instruksi/lokasi pickup yang sudah disetujui. Tidak ada QRIS/transfer aktif P0. Ketika quote stale, tampil panel `Harga atau stok berubah` dengan nilai lama/baru dan tindakan `Tinjau kembali`, jangan auto-submit ulang. Submit state `Membuat pesanan…` dan tombol disabled; jika network timeout, `Kami sedang memeriksa apakah pesanan sudah tercatat` + `Cek status / Coba lagi` dengan key sama. Jangan tampil berhasil sebelum server memastikan. Pertahankan form dalam state sesi halaman, jangan menyimpan PII ke localStorage. Setelah sukses arahkan ke detail order, hapus hanya item yang berhasil dipesan dari keranjang.

### 6.4 Detail dan riwayat pesanan

Card riwayat: order number, toko, tanggal WIB, ringkasan produk, total, status, tindakan lihat. Filter `Berjalan`, `Selesai`, `Dibatalkan`. Detail: heading status, penjelasan tindakan selanjutnya, timeline, metode penerimaan, alamat/kontak yang disnapshot, items dan total, status pembayaran terpisah, bantuan. Jangan gunakan progress bar yang menyiratkan estimasi waktu palsu. Tampilkan tenggat penjual jika pending.

| Status internal | Label pembeli | CTA yang relevan |
|---|---|---|
| pending | Menunggu konfirmasi toko | Batalkan pesanan, bantuan |
| accepted | Pesanan diterima | Lihat detail |
| preparing | Sedang disiapkan | Lihat detail |
| ready_for_pickup | Siap diambil | Lihat petunjuk pengambilan |
| out_for_delivery | Dalam pengantaran | Hubungi toko bila perlu |
| completed | Pesanan selesai | Belanja lagi (cek ketersediaan ulang) |
| rejected | Pesanan ditolak | Lihat alasan, cari produk lain |
| cancelled | Pesanan dibatalkan | Lihat alasan |
| expired | Konfirmasi kedaluwarsa | Pesan ulang jika tersedia |

Payment `unpaid`: Belum dibayar · `paid`: Tunai diterima · `void`: Tidak perlu dibayar. Cancel pending memerlukan dialog jelas `Batalkan pesanan?` dengan efek dan dua tombol; jangan menampilkan tombol cancel jika state tidak memungkinkan. Stale status → refresh dengan pesan `Status pesanan sudah berubah`. Ulasan/favorit P1, tidak menampilkan CTA dummy P0.

## 7. Seller experience

### 7.1 Onboarding toko

Langkah ringkas: identitas usaha → lokasi/kontak & layanan → review & kirim. Tampilkan progress label nyata; bisa kembali tanpa kehilangan input. Field wajib ditandai dengan teks. Nama usaha, deskripsi, kategori usaha opsional jika dipakai, lokasi publik, kontak yang ingin ditampilkan, pickup/delivery. Alamat private untuk verifikasi hanya bila prosedur sah dan dibutuhkan, bukan NIK/KTP upload. Toggle persetujuan tampil kontak publik harus default off. Setelah submit, page status bukan dashboard kosong. Pending: apa yang akan diperiksa, kanal bantuan; rejected: alasan dan `Perbaiki pengajuan`; active: `Tambah produk pertama`.

### 7.2 Dashboard seller

```text
Dapur Bu Siti                         [Inbox]
Hari ini • 17 Desember
┌────────────────────────────────────────┐
│ 4 pesanan baru menunggu konfirmasi     │
│ [Lihat pesanan]                        │
└────────────────────────────────────────┘
[ Penjualan selesai ] [ Produk aktif ]
[ Stok menipis      ] [ Dalam proses ]
+ Tambah produk       Kelola toko

Pesanan perlu diproses
#PD-...  2 item  Rp16.000    Menunggu
[ Lihat dan konfirmasi ]
... 
Beranda | Produk | Pesanan | Laporan | Toko
```

Utamakan action queue dibanding grafik besar. Pendapatan hanya dari pesanan completed/paid; jangan menyebut saldo yang dapat ditarik karena P0 bukan wallet. Tanggal/periode jelas, kondisi nol jujur. Dashboard seller suspended: banner alasan/status dan link bantuan; fitur publikasi/order baru diblokir, order aktif masih ditampilkan dengan aksi yang diizinkan PRD.

### 7.3 Produk dan inventory

List produk thumbnail, nama, status (Draft/Terbit/Habis/Diarsipkan/Diblokir), harga, stok total/varian, tindakan edit/arsip. Search dan filter sederhana. CTA `Tambah produk` selalu terlihat. Bulk delete bukan P0. Arsip memakai konfirmasi; jika ada histori transaksi jangan hard delete. Blocked menjelaskan alasan dan kanal bantuan, tidak dapat publish sendiri sebelum diperbolehkan.

Form produk (mobile satu kolom, desktop form + preview):

- Foto utama + hingga 4 tambahan, ambil kamera/galeri native browser; upload progress, cancel/retry, reorder accessible, preview crop; format/limit jelas. Foto gagal tidak dianggap berhasil.
- Nama, kategori, deskripsi plain text. Helper contoh singkat, bukan placeholder sebagai satu-satunya label.
- Harga rupiah: input numerik dengan format lokal, internal integer; stok tersedia bilangan bulat. Produk sederhana otomatis memiliki varian default. Toggle `Produk memiliki varian` membuka daftar nama varian, harga, stok; max 20; penghapusan varian berhistori jadi inactive.
- CTA `Simpan draft` sekunder, `Terbitkan produk` primer. Validasi inline dan summary, fokus ke error pertama. Preview konten publik sebelum publish. Warn unsaved changes saat keluar; no auto-save yang membuat produk terbit tanpa aksi.
- Stok: perubahan cepat melalui dialog adjustment dengan alasan, nilai sebelum/sesudah, version conflict refresh. Jangan mengubah stok dengan nilai absolut stale. Riwayat adjustment yang diperlukan untuk transparansi dapat ditampilkan pada detail inventory.

### 7.4 Pesanan seller

Tab `Baru`, `Diproses`, `Selesai`, `Lainnya`; badge hanya untuk count aktual. Pesanan baru card menampilkan waktu, total, item, fulfillment, kontak seperlunya, deadline. Detail order punya satu primary action sesuai state; `Tolak` sekunder/destruktif dengan alasan. Aksi `Terima pesanan` tidak mengurangi stok lagi. `Mulai siapkan` → `Siap diambil`/`Mulai antar` → `Selesaikan pesanan`. Pada final, konfirmasi `Barang sudah diserahkan dan pembayaran tunai sudah diterima` dengan checkbox/konfirmasi eksplisit. Jika belum, jangan marked paid. Pengecualian pembatalan accepted/preparing meminta reason. Order tidak ditemukan/forbidden tidak membocorkan toko lain.

### 7.5 Profil dan laporan toko

Toko: edit foto/logo, deskripsi, lokasi publik, kontak publik, toggle pickup/delivery, tarif flat per area aktif. Preview tampilan publik. Tarif baru tidak mengubah order lama. Area tak aktif tidak selectable untuk pesanan baru. Ringkasan laporan periode hari/minggu/bulan, jumlah selesai dan omzet paid; tampil metode perhitungan singkat. Grafik kecil jika data memadai, no chart jika kosong; jangan menampilkan proyeksi atau saldo fiktif. Ekspor P1.

## 8. Admin experience

Dashboard pengelola: toko menunggu review, laporan terbuka, pesanan aktif agregat, toko aktif, produk aktif, omzet agregat yang diizinkan. Tindakan pertama adalah review queue, bukan vanity metrics.

| Layar | Komponen utama | Guardrail UX |
|---|---|---|
| Verifikasi | antrean, detail usaha, histori review, approve/reject | alasan wajib untuk reject; konfirmasi keputusan; tidak minta NIK P0 |
| Toko | search/filter status, detail, suspend/reinstate | jelaskan dampak katalog/pesanan; alasan dan audit |
| Produk | listing, preview, block/unblock-to-draft | tidak mengedit diam-diam atas nama seller |
| Kategori/wilayah | daftar, create/edit/disable | disable menjelaskan dampak listing/layanan; tanpa hapus cascade |
| Pengaduan | status, detail relevan, resolution, bantuan | masking PII, akses minimum, histori |
| Audit | filter actor/action/time, request ID | read-only, tanpa token/alamat lengkap |

Desktop tables: sticky header bila perlu, pagination server, horizontal overflow hanya pada region tabel, bukan halaman; mobile cards dengan informasi esensial. Konfirmasi tindakan sensitif menampilkan nama entitas dan dampak nyata. Akses admin khusus, no self-registration. Operator tidak memiliki fitur edit saldo/pembayaran sembarangan.

## 9. Component system

| Komponen | Variasi / kontrak visual |
|---|---|
| Button | primary, secondary, quiet, danger; loading label, disabled, focus |
| IconButton | accessible name, 44 px target, tooltip desktop |
| Input/Textarea/Select | persistent label, helper, error, required/optional, input mode |
| SearchBar | clear button, submit, result count bila ada |
| ProductCard | default, unavailable, image fallback, price range |
| StoreCard | avatar, name, verification label, location, visit |
| Price | IDR format `Rp8.000`; total utuh, angka tabular |
| QuantityStepper | min/max/stock, disable boundaries, aria label |
| StatusChip | semantic text + icon, muted/pending/success/error |
| OrderCard/Timeline | role-specific summary/actions, chronological events |
| CheckoutSummary | subtotal/fee/total, method, freshness/error |
| BottomNav/Header/Sidebar | active state, responsive, safe-area |
| Modal/BottomSheet | focus trap, escape, close, restore focus, scroll lock |
| Toast/InlineAlert | toast nonblocking, inline errors persist; aria-live |
| Skeleton | matches layout, no fake data, no excessive shimmer |
| EmptyState | title, explanation, action when useful |
| Pagination/LoadMore | accessible page links/labels, preserve scroll |
| UploadField | progress, retry/remove/reorder, validation |
| ConfirmDialog | named target, consequences, explicit confirm/cancel |

Components Astro by default for presentational UI. Svelte only where state/interactivity necessary (cart, stepper, selection, checkout, seller forms, dashboards). Central tokens CSS + Tailwind mapping; shared component interfaces and a local component showcase route restricted to development/staging. No large UI library unless justified by accessibility and bundle budget.

## 10. States, feedback dan microcopy

| Keadaan | Copy usulan | Perilaku |
|---|---|---|
| Jaringan terputus | Koneksi terputus. Coba lagi saat internet tersedia. | public content tetap jika tersedia; transaksi disabled/offline |
| Produk habis | Stok sedang habis | disable buy; jangan sembunyikan harga |
| Harga berubah | Harga berubah sejak kamu memasukkan produk ke keranjang. | review quote baru |
| Konflik stok | Stok tidak cukup untuk jumlah yang dipilih. | tampil qty terkini bila tersedia |
| Timeout order | Pesanan belum dapat dipastikan. Periksa status sebelum mencoba lagi. | same key retry, jangan membuat duplikat |
| Seller pending | Pengajuan sedang diperiksa. | tampil support dan histori |
| Tidak ada data | Belum ada pesanan. | CTA relevan saja |
| 401 | Masuk untuk melanjutkan. | simpan return path aman |
| 403/404 privat | Halaman ini tidak tersedia untuk akunmu. | jangan bocor resource |
| 429 | Terlalu banyak permintaan. Coba lagi nanti. | hormati retry-after |
| 503 | Layanan sedang tidak tersedia. | retry aman; jangan klaim transaksi gagal/sukses jika belum pasti |
| Upload gagal | Foto belum berhasil diunggah. | retry tanpa kehilangan input |

Gunakan verba aktif: `Tambah ke keranjang`, `Buat pesanan`, `Terima pesanan`, `Simpan draft`. Jangan gunakan jargon `execute`, `tenant`, `CRUD`, `mutation`, `AI-powered`, atau placeholder beraroma AI di production. Hindari notifikasi berulang dan countdown agresif. Copy tidak menyalahkan pengguna.

## 11. Aksesibilitas dan performa UX

- Semantic HTML: satu H1, heading berurutan, nav/main/footer, label/fieldset, native links/buttons. Skip link, keyboard focus terlihat, modal focus management. Status asynchronous dengan `aria-live` yang tidak terlalu sering.
- Contrast AA minimal 4.5:1 normal text dan 3:1 large text / relevant non-text controls; audit actual rendering. Jangan gunakan warna saja untuk stok/status/error. Alt image informatif, dekoratif alt kosong. Touch 44 px. Zoom, reflow, keyboard test.
- Optimalkan font, responsive `<img srcset sizes>` jika variasi tersedia, width/height aspect ratio, hero LCP image eager dan foto bawah fold lazy, thumbnail yang benar. Hindari full-resolution pada grid. Jangan preload semua aset. Tidak ada video autoplay atau background animated canvas.
- Target internal initial JS storefront ≤100 KB compressed selain auth yang dimuat saat diperlukan (ukur, bukan jaminan); prioritaskan minim hydration. Dashboard budget ditetapkan berdasarkan M0; target CWV sesuai PRD. Test slow mobile network. Skeleton hanya jika SSR/island belum siap, tidak menunda HTML publik.
- P0 web responsif, PWA installable P1. Jika offline, baca konten publik yang memang tersedia; jangan cache halaman akun/order dalam service worker. Jangan menampilkan install prompt sebelum pengguna mendapat manfaat.

## 12. SEO dalam implementasi UI

Halaman publik wajib memiliki title/H1 unik, deskripsi produk nyata, breadcrumb dan link toko/category dalam HTML awal. Meta canonical, OG image dan structured data bersumber dari DTO publik yang sama. Jangan inject konten SEO hidden, keyword stuffing atau dummy review. Faceted URL/filter yang tidak dimaksud index menggunakan kebijakan canonical/noindex yang konsisten dengan blueprint. Detail produk habis masih dapat ditemukan dan status jelas. Halaman 404 memiliki navigasi kembali, status HTTP benar. Private route `noindex` + auth; staging tidak dipublikasikan.

## 13. Arah aset visual (anti AI-slop)

Foto asli produk UMKM diutamakan. Buat panduan untuk penjual: cahaya natural, latar sederhana, seluruh produk terlihat, foto tidak berlebihan filter. Untuk hero, pakai foto pasar/produk lokal yang memiliki hak penggunaan, bukan wajah/stok foto generik tanpa relevansi. Jika aset nyata belum tersedia, gunakan layout tipografi dan placeholder netral hanya di staging. Hindari gradient ungu/biru khas template AI, glassmorphism masif, blob dekoratif, card bertumpuk, badge tanpa fungsi, animasi tanpa tujuan, dashboard publik berisi statistik fiktif. UI harus terasa dibuat untuk desa, bukan mengganti logo pada template toko generik.

## 14. Checklist desain sebelum coding dan release

- [ ] Token, typography, icon, layout dan responsive breakpoints diwujudkan di stylesheet bersama.
- [ ] Wireframe home/listing/detail/cart/checkout/order + seller onboarding/dashboard/product/order + admin review diverifikasi pemilik proyek.
- [ ] Status, error dan CTA sesuai state machine PRD; tidak ada QRIS, rating, favorit, kurir atau fitur fase lanjut yang tampak aktif.
- [ ] Semua tombol punya aksi nyata atau tidak dirender; dummy data hanya dev/staging.
- [ ] Pengunjung bisa browsing tanpa login, lalu login mengembalikan ke checkout; tidak membuang cart lintas toko.
- [ ] Uji pengguna membeli dua item, pilih pickup/delivery, menanggapi harga berubah, dan menemukan status pesanan.
- [ ] Uji penjual menambah produk dengan foto, menerima order, selesai tunai, dan menangani stok; admin memverifikasi dan moderasi.
- [ ] Uji 320/360/390/430/768/1024/1440 px, zoom, keyboard, focus, kontras, jaringan lambat, offline, empty/error.
- [ ] Audit raw HTML publik, metadata dan screenshot visual; periksa tidak ada konten pribadi pada response cache.
- [ ] Brand final, foto, domain dan copy kebijakan disetujui; tidak menggunakan lambang resmi tanpa izin.

## 15. Instruksi untuk agent coding

Baca PRD dan blueprint sebelum membuat UI. Implementasikan fondasi tokens dan shell dahulu, lanjut katalog publik SSR, detail produk, cart/checkout, seller, admin. Gunakan data dari API contract; mock hanya untuk development dengan label jelas. Jangan membuat ulang aturan bisnis di frontend. Uji tiap layar dengan screenshot mobile/desktop dan interaksi nyata. Jika field/route belum ada, usulkan perubahan kontrak sebelum menyambung dummy action. Prioritaskan usability dan integritas transaksi daripada animasi atau fitur dekoratif. Jangan melakukan perubahan SID production tanpa persetujuan.

**Keputusan visual yang belum final:** nama/logo, palet, font, foto hero, dan detail branding dapat direvisi sesudah melihat prototipe. Wireframe teks bukan screenshot high-fidelity, belum ada pengujian usability atau pengukuran performa nyata. Dokumen ini cukup untuk memulai UI scaffold dan prototyping terarah.
