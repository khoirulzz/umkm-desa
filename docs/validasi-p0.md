# Matriks validasi P0 — Pasar Desa Lambanggelun

Acuan: [PRD v1.0](PRD.md), [blueprint](blueprint.md), [desain](desain.md), [operasi](operasi.md). Audit 17 Desember 2026. Dokumen ini bukan persetujuan rilis dan tidak mengubah ruang lingkup PRD.

## Bukti CI

- [Run 50048747220](https://github.com/khoirulzz/umkm-desa/actions/runs/50048747220), commit 64bf71c: Rust fmt/test/clippy, npm ci, type check, kontrak OpenAPI, frontend dan WASM build, batas WASM dan npm audit, runtime 5/5 lulus. Browser gagal pada perubahan harga varian.
- [Run 50049569289](https://github.com/khoirulzz/umkm-desa/actions/runs/50049569289), commit 06ba4fe (PR #2): runtime 6/6 lulus termasuk logout, expiry sesi, cache privat dan visibilitas media/sitemap lokal; browser gagal pada kasus varian yang sama.
- Commit 9033e81: kontrol produk dinonaktifkan sampai island Svelte siap, dugaan race hidrasi; verifikasi ulang belum selesai. Pengujian browser tetap wajib.

- [Run 50050724494](https://github.com/khoirulzz/umkm-desa/actions/runs/50050724494), commit afc0bd7: semua CI termasuk browser lulus. PR #1 merged ke main (0aee7a6).
- [Run 50050947411](https://github.com/khoirulzz/umkm-desa/actions/runs/50050947411), commit cc17dd1: regresi baru menemukan ID notifikasi ter-encode menghasilkan 404 untuk pemiliknya. Perbaikan khusus ID dan cursor notifikasi, serta pengujian paginasi, dikirim lewat PR #2. CI gabungan belum tervalidasi.

## Fitur P0

Status "sebagian teruji" berarti ada bukti otomatis untuk sebagian kriteria, bukan seluruh penerimaan. Semua fitur tetap membutuhkan validasi P0 pada staging.

| ID | Bukti / implementasi | Sisa validasi |
|---|---|---|
| F01 | Tautan SID kondisional di Site dan beranda | Domain/operator dan tautan dua arah disetujui; jangan ubah SID sekarang |
| F02 | Runtime SSR, pencarian, paginasi lulus | Filter lengkap, empty/error state, mobile |
| F03 | Detail SSR, metadata, stok, harga awal lulus | Interaksi varian browser lulus pada PR #1; kontak opsional |
| F04 | Runtime CSRF, token invalid, akses privat; PR #2 logout/expiry | Firebase Google/email link nyata di staging, pemulihan akun |
| F05 | Runtime pengajuan toko pending lulus | Form browser, penolakan dan pengajuan ulang |
| F06 | Runtime persetujuan toko dan blokir produk lulus | Suspensi, alasan, audit, alur pesanan lama |
| F07 | Runtime draf, unggah/sanitasi, publish dan stok lulus | Editor visual, batas foto/varian, arsip, pratinjau |
| F08 | Cart island dan validasi backend tersedia | Tambah dan navigasi checkout lulus browser PR #1; ubah/hapus, kelompok toko dan stok berubah perlu cakupan tambahan |
| F09 | Runtime quote, persaingan stok, idempotency, ongkir dan harga berubah lulus | Browser login gate/checkout dengan sesi sintetis lulus PR #1; Firebase nyata dan retry jaringan/recovery |
| F10 | Runtime akses pesanan sendiri dan batal lulus | Riwayat, detail, bantuan, deadline di browser |
| F11 | Runtime alur accept/prepare/dispatch/complete lulus | Pickup, reject, expiry, transisi ilegal, suspensi dan pengecualian |
| F12 | Runtime pembatalan, stok, omzet tunai lulus | Reject/expiry mengembalikan stok sekali; rekonsiliasi |
| F13 | Runtime admin RBAC, moderasi dan audit lulus | Antrean dan laporan admin, statistik agregat, resolusi |
| F14 | Runtime SSR, sitemap, noindex staging, 404 lulus; PR #2 moderasi sitemap | SEO production canonical, no-JS, validator structured data |
| F15 | Endpoint dan island notifikasi tersedia | Event order/pengajuan, unread/read, polling saat aktif |
| F16 | Halaman bantuan, privasi, syarat, laporan tersedia | Isi legal, kanal, operator dan kebijakan refund disetujui |

## Nonfungsional

- N01: browser PR #1 lulus pemeriksaan overflow beranda 320–1440 px dan alur pembeli sintetis; dashboard dan tugas lain belum diuji visual.
- N02: target CWV PRD belum diukur; lab jaringan terbatas dan data lapangan diperlukan.
- N03: uji fokus keyboard awal telah berjalan; audit WCAG 2.2 AA dan screen reader belum selesai.
- N04: Rust lint, npm audit gate, RBAC, CSRF, upload dan sesi lokal memiliki bukti; pemeriksaan keamanan menyeluruh dan staging belum selesai.
- N05: concurrent checkout, replay, harga berubah dan pembatalan lulus; reject/expiry/suspensi perlu regresi tambahan.
- N06: privasi, retensi, akses/koreksi dan penghapusan perlu keputusan operator.
- N07/N08/N09: resource staging, observabilitas, pemulihan backup, rollback, benchmark CPU, kuota dan biaya belum divalidasi.

## Urutan pekerjaan

1. Lulus browser tanpa melemahkan assertion; kumpulkan diagnostik jika masih gagal.
2. Gabungkan perbaikan CI dan regresi keamanan hanya setelah CI hijau; uji ulang kombinasi keduanya.
3. Tambahkan regresi reject, expiry, suspensi, notifikasi, laporan serta isolasi toko. Audit halaman pembeli, penjual, admin dan aksesibilitas.
4. Siapkan staging terisolasi sesuai ADR dan runbook; gunakan data fiktif. Uji Firebase, R2, Cron, backup-restore, CPU dan kuota.
5. Tutup keputusan terbuka PRD sebelum data nyata, perubahan SID atau go-live. P1/P2 bukan prioritas sekarang.

Tidak ada angka progres keseluruhan atau status siap production yang diklaim dari jumlah tes ini.
