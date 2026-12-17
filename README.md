# Pasar Desa Lambanggelun

Marketplace UMKM Desa Lambanggelun. Astro merender katalog dan halaman publik, Svelte menangani interaksi, dan API Rust berjalan pada Worker terpisah melalui service binding. D1 menyimpan pesanan, sesi, dan stok. R2 menyimpan foto.

Spesifikasi proyek tersedia di [PRD](docs/PRD.md), [blueprint](docs/blueprint.md), dan [desain](docs/desain.md). Keputusan runtime dicatat di [ADR 0001](docs/ADR-0001-runtime-pilot.md).

## Menjalankan secara lokal

Siapkan Node.js 22.23.4 atau lebih baru dan Rust melalui rustup. Jalankan dari root repositori setelah direktori Cargo masuk ke PATH.

```sh
npm ci
cargo install worker-build --version 0.9.0 --locked
npm run db:migrate
npm run db:seed
umask 077
openssl rand -hex 32 | awk '{ print "QUOTE_SIGNING_KEY=" $0 }' > apps/api/.dev.vars
npm run dev
```

Buka `http://localhost:3000`. Seed adalah data fiktif untuk katalog lokal. Untuk mencoba login dengan Firebase, isi variabel dari [contoh konfigurasi](apps/api/.dev.vars.example), aktifkan Google dan tautan email di project uji, dan daftarkan origin lokal. Pengelola diberikan role secara terkontrol melalui `village_roles` setelah identitasnya tercatat.

```sh
npm run check
cargo test --workspace --locked
cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings
npm run test:runtime
npx playwright install chromium
npm run test:browser
```

Uji runtime dan browser memakai database terisolasi dan membutuhkan hasil `npm run build` serta secret lokal di atas. Screenshot uji tersimpan di `test-results/`.

Lihat [panduan operasi](docs/operasi.md) untuk staging, backup, dan pemeriksaan pilot. Produksi bergantung pada resource Cloudflare, proyek Firebase, aset, dan keputusan operator yang disetujui.
