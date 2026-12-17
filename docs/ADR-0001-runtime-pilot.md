# ADR 0001 · Runtime dan identitas untuk uji P0

Astro Cloudflare 14 memerlukan Wrangler dan plugin Vite Cloudflare, sedangkan template resmi workers-rs membangun WASM melalui perintah build Wrangler. Monorepo menggunakan Wrangler untuk kedua Worker. Tanggal kompatibilitas 15 Desember 2026 mengikuti batas simulator yang dibundel adapter Astro. Sesi marketplace berada di D1 dan diverifikasi di API Rust.

Firebase Authentication menjadi kandidat implementasi Google dan tautan email. SDK hanya dimuat di halaman masuk. API mengirim token ke endpoint Identity Toolkit `accounts:lookup` pada project yang dikonfigurasi dan memeriksa issuer, audience, expiry, subject, serta status akun yang dikembalikan provider. Sesi menggunakan cookie opaque dengan hash token dan CSRF di D1. Alur Firebase harus diuji dengan project staging sebelum pilot. Uji lokal membuat sesi acak langsung pada D1 disposable, di luar mekanisme login aplikasi.

Batas awal 24 jam untuk konfirmasi dan data fiktif di seed mengikuti PRD. Ongkir, domain, kanal bantuan, kebijakan privasi dan identitas operasional menunggu persetujuan. Foto yang diunggah diproses ulang ke JPEG tanpa metadata sumber. Ukuran 1600 px dan biaya CPU harus diuji di Cloudflare staging sebelum menetapkan batas upload dan paket layanan.
