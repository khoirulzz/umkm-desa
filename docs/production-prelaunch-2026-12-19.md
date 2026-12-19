# Production prapeluncuran · 19 Desember 2026

URL: https://pasar-web-production.uniquefactuhl.workers.dev/. Tidak memakai Cloudflare Access. Hanya untuk pengujian halaman publik; jangan masukkan data warga atau mulai transaksi sebelum operator menyetujui rilis.

## Lingkungan

- Kandidat aplikasi `56c7d8e54fa7e608beb9f5dc6d23ce33e6953b7a` dari [CI 50275562979](https://github.com/khoirulzz/umkm-desa/actions/runs/50275562979). Hash ZIP web dan Rust diverifikasi. Aset web, modul SSR, dan modul Rust berasal dari build tersebut. Lapisan prapeluncuran di bawah hanya menambah noindex dan robots.
- Web: `pasar-web-production`, versi `da40bb7d-fc55-4b47-9dc2-f81a33c371fd`. `APP_ORIGIN` sama dengan origin di atas, `ENVIRONMENT=production`, `PUBLIC_TEST_MODE=true`, service binding `MARKET_API` menuju API production. workers.dev aktif; preview URL tidak aktif.
- API: `pasar-api-production`, versi `9cbd4811-482a-45c2-b139-2fc88564b483`. workers.dev dan preview URL tidak aktif. Cron `*/10 * * * *` terdaftar; eksekusi Cron production belum diverifikasi. Rate limit autentikasi 10/menit, tulis 30/menit, namespace terpisah dari staging. Log invocation nonaktif dan masking query string aktif. Secret quote dibuat baru dan disimpan sebagai Worker Secret.
- D1 `pasar-d1-production`: migrasi 0001–0004 tercatat, 1 desa, 6 kategori, 0 user/sesi/toko/produk/pesanan, 0 pelanggaran FK saat verifikasi. Jangan jalankan seed demo atau menyalin D1/sesi staging.
- R2 privat: `pasar-media-production` dan `pasar-quarantine-production`, APAC, tanpa URL r2.dev atau domain publik. Foto tetap melalui API dan pengecekan publikasi.
- Aplikasi Access dan versi web staging tetap utuh. Tidak ada perubahan pada SID, DNS domain kustom, atau branch main. Tidak mengaktifkan deploy otomatis dari GitHub.

## Pemeriksaan

Beranda dan katalog kosong berhasil dibuka di browser tanpa OTP Access. CSS build termuat. `/api/v1/config` mengembalikan `identity: null`, `sid_url: null`, dan `support_url: null`. `/akun` menampilkan pemberitahuan layanan masuk belum tersedia. `/robots.txt` menolak perayapan; URL tetap dapat dibuka langsung.

## Membuka login dan pilot

Siapkan proyek Firebase *khusus production*. Gunakan domain resmi production di Authorized domains, set `IDENTITY_AUDIENCE`, `IDENTITY_ISSUER`, `FIREBASE_API_KEY`, dan `FIREBASE_AUTH_DOMAIN` di API dan `FIREBASE_AUTH_DOMAIN` di web. Jangan gunakan identitas Firebase staging. Google memerlukan alamat dukungan publik yang disetujui dan diuji oleh Ulum. Tetapkan verifikasi email, privasi, ketentuan, retensi, kontak bantuan, area/ongkir dan kapasitas unggah sebelum menerima data nyata. Jalankan uji otorisasi ulang dengan akun uji terpisah.

Jika hosting perlu dihentikan, nonaktifkan workers.dev pada `pasar-web-production` saja. Jangan menghapus D1/R2 atau melepas proteksi staging untuk rollback. Saat mengganti mode prapeluncuran, hapus juga aturan X-Robots-Tag tambahan dari aset hanya setelah rilis disetujui.

## Lapisan prapeluncuran saat deploy

Sertakan modul `prelaunch.mjs` berdampingan dengan build `entry.mjs` dan pilih `prelaunch.mjs` sebagai entrypoint Worker. Tambahkan aturan `/*\n  X-Robots-Tag: noindex, nofollow` pada `client/_headers` tanpa menghapus aturan cache aset.

```js
import app from "./entry.mjs";

export default {
  async fetch(request, env, context) {
    if (env.PUBLIC_TEST_MODE !== "true") return app.fetch(request, env, context);
    if (new URL(request.url).pathname === "/robots.txt") {
      return new Response("User-agent: *\nDisallow: /\n", {
        headers: { "Content-Type": "text/plain; charset=utf-8", "X-Robots-Tag": "noindex, nofollow" },
      });
    }
    const response = await app.fetch(request, env, context);
    const headers = new Headers(response.headers);
    headers.set("X-Robots-Tag", "noindex, nofollow");
    return new Response(response.body, { status: response.status, statusText: response.statusText, headers });
  },
};
```
