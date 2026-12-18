# Blueprint teknis — Pasar Desa Lambanggelun

**Versi:** 1.0 · **Tanggal:** 17 Desember 2026 · **Status:** rancangan implementasi, belum diuji runtime  
**Acuan:** [PRD.md](PRD.md), [desain.md](desain.md). PRD memegang aturan produk; blueprint menerjemahkannya ke sistem. Jika konflik, catat ADR sebelum mengubah baseline.

## 1. Keputusan arsitektur

Gunakan modular monolith Rust untuk domain dan API, Astro sebagai web frontend, Svelte sebagai interactive islands, Tailwind CSS untuk styling, D1 sebagai database transaksional utama, dan R2 Standard untuk objek media. Tidak ada VPS. Satu monorepo, dua Worker terpisah, satu database utama per environment. Hindari microservices, ORM kompleks, Redis, dan sharding prematur.

```mermaid
flowchart TD
    SID[SID Laravel independen] -->|Tautan publik| WEB
    U[Browser pembeli, penjual, admin] -->|HTTPS same origin| WEB[Astro Worker + Static Assets]
    WEB -->|Service binding: MARKET_API| API[Rust Worker / workers-rs]
    API --> D1[(D1: transaksi & metadata)]
    API --> R2[(R2: media publik / staging)]
    API --> IDP[Managed Identity / JWKS]
    CRON[Scheduled event] --> API
    U -->|Foto publik, cek status| MEDIA[Endpoint media Worker]
    MEDIA --> R2
```

- Frontend menjadi satu public origin. SSR Astro mengambil data lewat service binding; `/api/v1/*` pada origin yang sama diproxy ke Rust tanpa akses D1 langsung. Jangan percaya header identitas dari browser; Rust memverifikasi sesi sendiri. API Worker tidak diekspos ke internet (`workers_dev` dan preview publik dinonaktifkan pada production jika konfigurasi mendukung). Aset statis dilayani langsung tanpa menjalankan SSR jika memungkinkan.
- Domain usulan `pasar.desalambanggelun.web.id`, origin media publik terpisah jika diperlukan. Gunakan HTTPS. SID hanya menambah kartu/tautan dan tidak mengirim NIK, token, session cookie, atau data penduduk. Cookie host-only marketplace tidak dibagikan ke parent domain.
- Astro hybrid: halaman publik dinamis SSR, halaman informasi prerender, halaman privat memakai shell terproteksi dan Svelte. Svelte tidak memerlukan SvelteKit. Frontend bukan sumber kebenaran untuk harga, role, stok atau order.
- Deployment baru menggunakan Workers Static Assets, bukan Pages Functions untuk Rust. Jika ingin Pages sebagai hosting statis saja, tetap butuh SSR Worker untuk URL dinamis; baseline tidak mengambil pendekatan itu.
- Target Rust `wasm32-unknown-unknown` dengan workers-rs dan worker-build. Hindari asumsi Tokio socket, OS threads, filesystem, native SQLite atau driver native PostgreSQL tersedia. Pilih crate berdasarkan kompatibilitas WASM dan uji ukuran bundle. Pin toolchain/dependency setelah M0, tidak memilih versi spekulatif.

## 2. Struktur monorepo

```text
pasar-desa/
├── apps/
│   ├── web/                     # Astro + Svelte + TypeScript
│   │   ├── src/pages/            # SSR, SSG, /api proxy
│   │   ├── src/layouts/
│   │   ├── src/components/      # Astro presentational
│   │   ├── src/islands/          # Svelte interactive
│   │   ├── src/features/         # catalog, cart, seller, admin
│   │   ├── src/lib/              # typed API client, money, seo
│   │   ├── src/styles/           # tokens, global.css
│   │   └── public/
│   └── api/                     # Rust Worker runtime entrypoint
│       ├── src/http/             # handlers, middleware, errors
│       ├── src/infra/            # D1, R2, identity, clock
│       ├── src/jobs/             # expiry, cleanup, notifications
│       └── src/lib.rs
├── crates/
│   ├── domain/                  # entities, state machine, Money
│   ├── application/             # use cases and repository ports
│   └── contracts/               # serializable DTOs
├── database/
│   ├── migrations/              # numbered, append-only SQL
│   └── seeds/                   # fictional, dev/staging only
├── contracts/openapi.yaml       # versioned API contract
├── packages/api-client/         # generated TS types/client
├── tests/e2e/                   # browser tests, concurrency
├── docs/                        # PRD, blueprint, desain, ADR/runbooks
├── .github/workflows/
├── Cargo.toml                   # workspace
├── Cargo.lock
└── package.json                 # JS workspace
```

Domain bebas Cloudflare SDK. Application melakukan orkestrasi use case melalui repository ports. Infrastructure D1 menjalankan prepared statements dan batch. Repository transaksi sebaiknya mengekspos operasi seperti `create_order_atomic`, bukan transaksi generik interaktif yang D1 tidak sediakan. OpenAPI menjadi kontrak lintas TS/Rust; CI memeriksa drift dengan schema validation. Hindari mengimplementasikan aturan domain secara ganda di Svelte. Format Rust `cargo fmt`, lint `cargo clippy`, unit test native untuk domain, build WASM dan test runtime untuk adapter.

## 3. Modul dan boundary

| Modul | Tanggung jawab | Invarian |
|---|---|---|
| Identity | Provider verification, sesi, account, role | Identitas provider `issuer + subject` unik; role server-side |
| Village | Konfigurasi desa dan area | Satu desa aktif P0; resolusi tenant dari host/config, bukan input bebas |
| Stores | Pengajuan, review, status, delivery | Pemilik sah; active untuk order baru |
| Catalog | Produk, kategori, varian, media | Harga integer; minimal satu varian aktif; hanya published + active publik |
| Cart | Cart client-side dan quote | Cart tidak mereservasi stok; quote tidak mengikat sebelum commit |
| Orders | Checkout, order, state transitions | Satu toko/order; snapshot immutable; idempotency; no oversell |
| Inventory | Adjust, reserve, release | Stok tersedia ≥0; perubahan berjejak |
| Payments | Tunai, confirmation | Tidak paid sebelum serah terima; paid/void konsisten |
| Notifications | In-app inbox, read status | Hanya penerima; dibuat atomik dengan event bisnis |
| Moderation/Support | Reports, admin decisions | Reason wajib pada tindakan tertentu; audit |
| SEO/Reporting | Read models, sitemap, agregat | Publik tanpa PII, seller scope, analytics agregat |

## 4. Data model D1

Konvensi: `TEXT` UUID/ULID yang kompatibel WASM dan CSPRNG runtime (jangan asumsi default crate random mendukung wasm), timestamp `INTEGER` epoch milliseconds UTC, money `INTEGER` rupiah (batas domain agar tidak overflow JavaScript safe integer), boolean `INTEGER CHECK IN (0,1)`. UTC disimpan, WIB ditampilkan. Foreign keys dan CHECK di setiap tabel relevan. IDs bukan otorisasi. Slug unik dalam desa, immutable setelah publish atau gunakan redirect mapping eksplisit. Soft archive untuk entitas transaksi. Tidak menyimpan foto blob.

| Tabel | Kolom inti (selain PK `id`, timestamps jika relevan) | Constraint / relasi |
|---|---|---|
| villages | slug, name, status | slug unique |
| users | display_name, phone_private, status | PII minimal, phone bukan primary identity |
| identities | user_id, issuer, subject | UNIQUE(issuer,subject), FK users |
| village_roles | village_id, user_id, role | UNIQUE(village_id,user_id,role); admin scope |
| sessions | user_id, token_hash, expires_at, revoked_at | hash unique; index expiry; opaque token random |
| stores | village_id, owner_id, slug, name, description, public_contact, public_location, status, version | UNIQUE(village_id,slug), UNIQUE(village_id,owner_id) P0 |
| store_members | store_id, user_id, role | UNIQUE(store_id,user_id); hanya owner aktif P0 |
| store_reviews | store_id, actor_id, decision, reason | histori verifikasi (bukan rating) |
| areas | village_id, name, active | UNIQUE(village_id,name) |
| store_delivery | store_id, area_id, fee_idr, active | UNIQUE(store_id,area_id); fee ≥0; pickup flag di stores |
| categories | village_id, slug, name, sort_order, active | UNIQUE(village_id,slug) |
| products | village_id, store_id, category_id, slug, name, description, status, version | UNIQUE(village_id,slug), FK store/category satu desa |
| product_variants | product_id, label, price_idr, available_stock, active, version | UNIQUE(product_id,label); price>0, stock≥0 |
| media_objects | village_id, store_id, object_key, state, content_type, bytes, checksum, expires_at | key unique, staging/published/orphan |
| product_images | product_id, media_id, position, alt_text | UNIQUE(product_id,position); media scope sama |
| orders | village_id, store_id, buyer_id, order_number, status, fulfillment, subtotal_idr, delivery_fee_idr, total_idr, recipient_name, recipient_phone, address_snapshot, area_id, store_name_snapshot, pickup_instructions_snapshot, confirm_by, version | UNIQUE(village_id,order_number); total = subtotal + fee; pickup address nullable |
| order_items | order_id, variant_id, product_name_snapshot, variant_label_snapshot, unit_price_idr, quantity, line_total_idr | UNIQUE(order_id,variant_id); qty>0; total=price*qty |
| inventory_movements | variant_id, order_item_id nullable, kind, delta, actor_id nullable, reason, request_key | UNIQUE(order_item_id,kind) untuk reserve/release; UNIQUE(request_key) untuk adjustment |
| payments | order_id, method, amount_idr, status, paid_at | UNIQUE(order_id), status unpaid/paid/void; amount=total |
| order_events | order_id, from_status, to_status, actor_id nullable, reason, event_version | UNIQUE(order_id,event_version) |
| idempotency_keys | actor_id, scope, key, request_hash, resource_id, expires_at | UNIQUE(actor_id,scope,key) |
| notifications | village_id, user_id, event_key, kind, resource_id, read_at | UNIQUE(user_id,event_key) |
| reports | village_id, reporter_id, target_type, target_id, description, status, resolution | target ownership/existence diverifikasi; tidak polymorphic FK palsu |
| audit_logs | village_id, actor_id, action, entity_type, entity_id, request_id, reason, safe_metadata | append-only pada aplikasi, tidak menyimpan secret/PII penuh |
| job_runs | job_key, cursor, updated_at | hanya bila diperlukan untuk job terbatas dan retry |

Tabel rating/favorites, digital payments/refunds, shipment courier dan payout bukan bagian schema aktif P0; tambahkan migration saat fiturnya disetujui. Cart lokal tidak memerlukan tabel P0; hanya variant ID dan jumlah di localStorage, tidak ada data kontak/token. Batasi jumlah dan rekonsiliasi dari server.

### 4.1 Relasi dan isolasi

```mermaid
erDiagram
    VILLAGES ||--o{ STORES : contains
    USERS ||--o{ STORES : owns
    STORES ||--o{ PRODUCTS : publishes
    CATEGORIES ||--o{ PRODUCTS : groups
    PRODUCTS ||--o{ PRODUCT_VARIANTS : has
    PRODUCTS ||--o{ PRODUCT_IMAGES : displays
    USERS ||--o{ ORDERS : places
    STORES ||--o{ ORDERS : fulfills
    ORDERS ||--|{ ORDER_ITEMS : contains
    PRODUCT_VARIANTS ||--o{ ORDER_ITEMS : references
    ORDER_ITEMS ||--o{ INVENTORY_MOVEMENTS : records
    ORDERS ||--|| PAYMENTS : has
    ORDERS ||--o{ ORDER_EVENTS : tracks
```

Entitas utama menyimpan `village_id`. Gunakan composite FK bila relasi lintas desa dapat terjadi, misalnya `products(village_id,store_id)` → `stores(village_id,id)` dengan unique parent composite. Tabel anak yang tidak menyimpan village_id selalu diakses lewat join parent terotorisasi. Query seller selalu scoping `store_id` milik actor; pembeli `buyer_id`; admin `village_id`. UI route guard tidak cukup. Media juga scope store.

### 4.2 Index dan query

- `products(village_id,status,category_id,created_at,id)`, `products(store_id,status,created_at,id)`, `product_variants(product_id,active)`.
- `orders(village_id,buyer_id,created_at,id)`, `orders(store_id,status,created_at,id)`, `orders(status,confirm_by,id)` untuk expiry.
- `notifications(user_id,read_at,created_at,id)`, `reports(village_id,status,created_at)`, `stores(village_id,status,created_at)`, `sessions(expires_at)`.
- Index FK yang sering dijoin, jangan index semua kolom. Uji `EXPLAIN QUERY PLAN` untuk public listing, seller orders, search dan expiry; ukur rows_read/rows_written termasuk index. Cursor pagination berbasis `(created_at,id)` atau sort key yang stabil, default 20 maks 50. Jangan N+1. Gunakan agregat terbatas untuk dashboard.
- Search awal: exact/prefix normalized name/store/category dengan batas query dan hasil; jika substring dibutuhkan, validasi FTS5 dan trigger sinkronisasi di staging. Jangan menggunakan `%term%` scan tanpa budget. Tidak perlu search engine eksternal untuk pilot.

## 5. Transaksi checkout dan inventory

### 5.1 Quote dan commit

`POST /checkout/quote` mengambil varian dari DB, memeriksa toko, area, stok, harga, membuat hasil ringkasan termasuk fingerprint canonical dari item/harga/ongkir dan waktu berlaku singkat (misal 5 menit). Quote bukan reservation. `POST /orders` menerima item, fulfillment, area/alamat, fingerprint dan idempotency key; backend ulangi validasi, jangan percaya totals. Bind parameter, limit body, kuantitas dan jumlah baris. Jika harga berubah, kembalikan `409 PRICE_CHANGED` beserta quote baru yang harus disetujui.

Urutan commit berikut **wajib satu `D1.batch()`**, bukan rangkaian query write terpisah. D1 tidak menerima `BEGIN/COMMIT` manual pada API batch. Hasil pre-read hanya optimisasi; kondisi harus ditegakkan saat commit.

1. Insert idempotency record dengan unique `(actor,scope,key)` dan hash request. Resource ID order sudah digenerate. Tidak ada FK immediate dari record ini ke order yang belum dibuat.
2. Insert order berstatus pending dari authoritative validated snapshot; guard toko active, fulfillment/area/fee aktual dan fingerprint item. Gunakan trigger/constraint untuk menggagalkan kondisi stale secara eksplisit (bukan sekadar INSERT SELECT nol baris). Sebagai opsi, simpan expected store/delivery version dan periksa di trigger order.
3. Insert order_items satu statement per item (maks 10), masing-masing trigger memeriksa variant active, published product, store match, harga snapshot sama, stok cukup. Trigger melakukan conditional decrement dan `RAISE(ABORT, ...)` bila tidak berhasil. Insert reserve inventory movement di trigger.
4. Insert payment unpaid, order event, notifikasi seller. Guard final subtotal = SUM(items) dan jumlah item sesuai expected pada langkah terakhir, misalnya trigger insert payment; kegagalan rollback semua.
5. Batch commit. Jika unique idempotency collision, baca record committed dari primary; jika hash sama, kembalikan order yang sudah ada; jika beda, 409 `IDEMPOTENCY_CONFLICT`. Jika error lain, mapping aman; jangan menganggap setiap unique error adalah retry.

Contoh pola SQL **ilustratif**, bukan migration lengkap. Agent harus menguji sintaks dan error mapping di D1 aktual. `order_items.id` diberikan server, order parent sudah ada di batch. Inventory movement memiliki unique `(order_item_id,kind)`.

```sql
CREATE TRIGGER reserve_on_order_item
AFTER INSERT ON order_items
BEGIN
  UPDATE product_variants
  SET available_stock = available_stock - NEW.quantity,
      version = version + 1
  WHERE id = NEW.variant_id
    AND active = 1
    AND price_idr = NEW.unit_price_idr
    AND available_stock >= NEW.quantity
    AND EXISTS (
      SELECT 1 FROM products p
      JOIN orders o ON o.id = NEW.order_id
      JOIN stores s ON s.id = p.store_id
      WHERE p.id = product_variants.product_id
        AND p.store_id = o.store_id AND p.village_id = o.village_id
        AND p.status = 'published' AND s.status = 'active'
        AND o.status = 'pending'
    );
  SELECT CASE WHEN changes() <> 1
    THEN RAISE(ABORT, 'STOCK_OR_PRICE_CONFLICT') END;
  INSERT INTO inventory_movements
    (id, variant_id, order_item_id, kind, delta, request_key)
  VALUES ('reserve:' || NEW.id, NEW.variant_id, NEW.id,
          'reserve', -NEW.quantity, 'reserve:' || NEW.id);
END;
```

Lengkapi created_at/default, actor, constraints dan index pada migration nyata. Validasi perubahan ongkir dan status toko juga wajib. **UPDATE nol baris bukan error otomatis**; jangan mengandalkan batch rollback tanpa constraint/trigger yang benar-benar gagal. Snapshot nama publik juga harus dibaca konsisten atau divalidasi version ketika diperlukan. Jangan melakukan pembayaran eksternal di tengah batch.

### 5.2 State transition, release dan expiry

Gunakan SQL conditional update dengan `WHERE id=? AND version=? AND status=?` serta role/ownership guard; transisi yang tidak mengubah row → conflict, tidak boleh membuat event palsu. Desain transisi sebagai satu update yang trigger-nya membuat event, notification, payment update, release stok jika masuk terminal void; atau batch dengan explicit failing guard sebelum side effect. Gunakan `OLD.status` dan `NEW.status`, `version = OLD.version + 1`, deadline dan metode fulfilment. Simpan reason/actor secara terstruktur pada transition context yang dipersist bersama update (bukan global variable). Trigger menolak transisi yang tidak diizinkan, aplikasi memvalidasi role tambahan. Release: insert unique inventory movement per item dan update stok berdasarkan row yang benar dalam transaksi sama; jangan menjalankan release saat retry transition tidak berhasil. Completed mengubah payment paid dan tidak menyentuh stok. Audit admin pengecualian.

Cron expiry (usulan 5–15 menit, sesuaikan plan) mengambil batch kecil pending melewati `confirm_by`, menggunakan transisi CAS yang sama; bounded retries, cap per invocation dan log backlog. Acceptance selalu menolak `now >= confirm_by` walau cron belum berjalan. Saat suspended, pending order dapat ditolak atau dibatalkan, accepted order dapat diselesaikan; seller tidak dapat publish/order baru. Jangan menggunakan KV sebagai ledger atau lock stok.

### 5.3 Kasus gagal wajib

- Dua checkout satu stok terakhir → tepat satu commit; lainnya 409. Item kedua gagal → item pertama dan order ikut rollback.
- Retry setelah timeout sukses → satu order, satu set movement dan notifikasi. Key sama payload beda → 409.
- Cancel dan accept bersamaan → satu versi sukses; yang kalah refresh. Cancel/expire ulang tidak restore kedua kali.
- Harga/ongkir berubah, toko suspended, varian archived di antara quote dan create → conflict atau unavailable tanpa commit.
- Pesanan terminal tetap dapat dibaca meski produk archived. Snapshot dan total tidak diubah.

## 6. Kontrak API v1

Prefix same-origin `/api/v1`. JSON UTF-8, ISO timestamp pada API, integer rupiah, cursor opaque. Semua mutasi butuh sesi kecuali login exchange; CSRF origin + token. Error envelope:

```json
{"error":{"code":"STOCK_CHANGED","message":"Stok berubah. Periksa keranjang.","fields":{},"request_id":"req_example"}}
```

Success list `{"data":[],"page":{"next_cursor":null}}`; detail `{"data":{}}`. HTTP 400 malformed, 401 no session, 403 forbidden, 404 unknown atau resource privat yang tak boleh diungkap, 409 state/idempotency conflict, 422 domain validation, 429 throttled, 503 DB/quota dependency error. Tidak bocorkan SQL stack/error mentah. Semua path di bawah relatif ke prefix.

| Method + route | Actor | Fungsi |
|---|---|---|
| GET /catalog/products | publik | q, category, store, cursor, limit, sort allowlist |
| GET /catalog/products/:slug | publik | detail dan varian published |
| GET /catalog/stores | publik | daftar toko aktif, q, cursor, limit |
| GET /catalog/stores/:slug | publik | profil toko dan paginated products |
| GET /catalog/categories | publik | kategori aktif |
| GET /catalog/areas | publik | wilayah layanan publik |
| GET /catalog/sitemap | service/publik aman | URL canonical terbit per cursor |
| POST /auth/session | publik | exchange provider token yang diverifikasi |
| DELETE /auth/session | user | revoke sesi, clear cookie |
| GET/PATCH /me | user | profil minimal |
| POST /stores/applications | user | pengajuan/reapply dengan validasi |
| GET /me/store | user | status pengajuan/toko sendiri |
| PATCH /seller/store | seller | profil, pickup, tarif area (version) |
| GET/POST /seller/products | seller active (GET terbatas saat suspended) | list/create draft |
| GET/PATCH /seller/products/:id | seller | detail/update termasuk varian tervalidasi |
| POST /seller/products/:id/publish | seller | publish (version) |
| POST /seller/products/:id/archive | seller | archive (version) |
| POST /seller/media | seller active | upload terotorisasi, limit dan validation |
| DELETE /seller/media/:id | seller | orphan/detach jika tidak direferensi |
| POST /seller/variants/:id/adjust-stock | seller active | delta, reason, version, idempotency |
| POST /checkout/quote | buyer | authoritative quote, satu toko |
| POST /orders | buyer | create; Idempotency-Key wajib |
| GET /orders | buyer | order sendiri, cursor |
| GET /orders/:id | buyer | detail sendiri |
| POST /orders/:id/cancel | buyer | pending saja, version |
| GET /seller/orders | seller | list toko, filter status |
| GET /seller/orders/:id | seller | detail toko |
| POST /seller/orders/:id/transition | seller | action, reason, version |
| GET /seller/summary | seller | order counts, sales, low stock |
| GET /notifications | user | milik sendiri |
| POST /notifications/:id/read | user | mark read idempotent |
| POST /reports | user | report produk/toko/order yang sah |
| GET /admin/store-applications | admin | antrean dan detail review |
| POST /admin/stores/:id/decision | admin | approve/reject/suspend/reinstate, reason/version |
| POST /admin/products/:id/moderate | admin | block/unblock to draft, reason/version |
| GET/POST /admin/categories | admin | list/create kategori |
| PATCH /admin/categories/:id | admin | edit/disable |
| GET/POST /admin/areas | admin | list/create area |
| PATCH /admin/areas/:id | admin | edit/disable |
| GET /admin/reports | admin | list kasus |
| PATCH /admin/reports/:id | admin | status/resolution |
| POST /admin/orders/:id/cancel | admin | pengecualian sesuai PRD, reason/version |
| GET /admin/summary | admin | agregat desa |
| GET /admin/audit | admin terbatas | audit aman, pagination |
| GET /health | internal | liveness; readiness terpisah tanpa rincian secret |

Contoh request create (nilai fiktif):

```json
{"store_id":"store_1","items":[{"variant_id":"var_1","quantity":2}],"fulfillment":"delivery","area_id":"area_1","recipient":{"name":"Pembeli Uji","phone":"08000000000","address":"Alamat pengujian"},"quote_fingerprint":"opaque-server-generated"}
```

Header `Idempotency-Key: <uuid>`; server return 201 atau 200 untuk replay dengan resource yang sama. Fingerprint dibuat server dan diulang saat commit; jika diimplementasi token bertanda tangan, expiry dan scope harus diverifikasi. Version untuk perubahan resource. Idempotency record dipertahankan minimal sepanjang retry horizon yang disetujui (usulan 7 hari); jangan purge jika menyebabkan order aktif dapat diduplikasi; order number tetap unik. Client menyimpan key pending sampai hasil pasti, bukan membuat key baru pada timeout.

## 7. Autentikasi, keamanan dan privasi

- M0 pilih managed identity (kandidat Firebase Auth/Google identity + email link) untuk menghindari password hashing dan OTP buatan sendiri di CPU free tier. Jangan menganggap SMS/WhatsApp OTP gratis. Provider harus menawarkan cara pemulihan akun, akses pengguna non-Google yang realistis, biaya yang disetujui, dan verifikasi token kompatibel WASM. Jika pilihan belum lolos, blokir auth production; tidak membuat dummy login.
- Client login melalui SDK provider; Rust verifikasi signature, issuer, audience, subject, expiry, nonce sesuai flow, serta provider-specific claims dan revocation policy. JWKS/cert di-cache sesuai header, key rotation, gagal tertutup. Pilih library/WebCrypto audited, test token forged/expired/wrong audience. Tidak menjadikan email sebagai unique identity lintas provider tanpa verified linking.
- Exchange menjadi opaque random token 256 bit, hanya hash token disimpan D1. Cookie `__Host-pasar_session; Path=/; Secure; HttpOnly; SameSite=Lax`, tanpa Domain; rotasi saat login/privilege change, TTL usulan 7 hari dengan idle policy bila perlu, revoke saat logout/block/role change. Sesi lookup terindeks; jangan simpan JWT/session dalam localStorage. Logout provider sesuai desain, tidak otomatis logout SID.
- CSRF token synchronizer/session-bound dan validasi Origin pada mutasi termasuk login exchange (ikuti proteksi flow provider); reject unsafe cross-origin. CORS default tertutup karena origin sama. Astro proxy whitelist headers, no user-supplied internal identity header. SSR privat no-store, tidak meneruskan Set-Cookie ke cache.
- RBAC dan ownership setiap use case, village scope dari config, admin tidak self-register; bootstrap admin lewat prosedur terkontrol, MFA provider bila tersedia, audit role change. Jangan ekspose PII pada listing, sitemap, log atau laporan agregat. Seller hanya melihat kontak/alamat pembeli yang diperlukan untuk fulfill order sendiri.
- Query bind, sort allowlist, body size limits, rate limits per IP/account/action (Cloudflare WAF/rate limiting atau primitive konsisten bila perlu), Turnstile pada abuse-prone flows jika diperlukan. Escape user content, deskripsi plain text P0, CSP dengan integrasi auth yang diizinkan, HSTS, frame protection, referrer policy dan permissions policy. Jangan pakai raw HTML dari penjual.
- Audit log minimal actor/action/target/reason/request ID, tanpa token, password, alamat lengkap. Data retensi, akses, koreksi, penghapusan/anonymization dan kewajiban transaksi disahkan operator sebelum launch; tidak otomatis menghapus ledger. Backup juga dianggap data sensitif. Siapkan kebijakan privasi dan mekanisme keluhan sesuai penilaian hukum yang relevan.

## 8. R2 dan pipeline media

Gunakan bucket private staging dan media publik terpisah; hanya foto produk/profil/banner yang memang dimaksud publik. Upload melalui Rust Worker terotorisasi untuk MVP (batas 2 MB setelah kompresi client; max dimensi usulan 1600 px, thumbnail 320–640 px; 5 foto). Client compress WebP/JPEG, server tetap validasi magic bytes, ukuran, dimensi dan format, tolak SVG, HTML, file executable; jangan mempercayai MIME. Untuk decode penuh/strip EXIF jika diperlukan gunakan layanan image processing yang disetujui dan benchmark; jangan memaksa CPU free. Jika validasi tidak memadai, jangan publish. R2 staging private sampai lolos, object key random immutable per desa/toko, metadata D1 terkait. Public hanya file yang disanitasi; serve `Content-Type` benar dan `nosniff`, media origin tanpa cookie sesi. Gunakan Worker sebagai pintu akses media di staging dan produksi. Kedua bucket tetap privat, tanpa custom domain publik atau r2.dev. Worker mengecek foto dan produk masih terbit serta toko masih aktif pada setiap permintaan gambar. Gunakan `Cache-Control: private, no-store` agar moderasi berlaku saat tautan dibuka lagi. Hapus orphan setelah grace period, jangan hapus media yang masih direferensi. Skenario upload berhasil/DB gagal → orphan cleanup; DB reference dibuat setelah object valid. Backup inventory objek terpisah dari D1; D1 restore tidak merestore R2.

## 9. Rendering, SEO, cache dan PWA

| Route | Rendering | Cache/index |
|---|---|---|
| `/` | SSR | public short TTL, index |
| `/produk`, `/kategori/[slug]`, `/produk/[slug]`, `/toko`, `/toko/[slug]` | SSR | public short TTL, canonical + index |
| `/cari?q=` | SSR + island filter | noindex; tidak cache search arbitrer |
| `/tentang`, `/panduan`, `/privasi`, `/ketentuan`, `/bantuan` | prerender | index bila relevan, cache static |
| `/masuk`, `/keranjang`, `/checkout`, `/akun/*`, `/jual/*`, `/admin/*` | protected SSR shell + Svelte, keranjang/login publik | noindex, private/no-store untuk respons personal |
| `/sitemap.xml`, `/robots.txt` | sitemap dinamis, robots statis | sitemap short TTL, hanya publik canonical |
| `/api/v1/*` | Rust | default no-store; hanya explicit public GET boleh cache |

Astro output server dengan `prerender=true` untuk halaman statis; pin adapter resmi Cloudflare dan Svelte integration sesuai versi. Gunakan native HTML links untuk katalog, Svelte islands `client:load` hanya keranjang/CTA penting dan `client:visible` untuk nonkritikal. Jangan hydrate seluruh beranda. Dashboard boleh memakai island besar. HTML SSR harus berisi nama, deskripsi, foto, harga, status ketersediaan, breadcrumbs dan link toko tanpa JS.

Cache P0: TTL katalog 30–60 detik sebagai usulan; cache hanya payload publik yang sama untuk semua user, key canonical URL + whitelist query, jangan cache response dengan Authorization/Cookie atau Set-Cookie. Public UI header tidak menyisipkan nama user dalam HTML cache; state akun dimuat island terpisah. Invalidation setelah mutasi bila bisa; TTL bounded menjadi fallback. Jangan cache harga/stock pada quote/order; SSR/OG/structured data mengikuti snapshot katalog yang sama. Cache tidak selalu menghemat request billing Worker; ukur. 404 sebenarnya untuk unknown/draft, 410 untuk penghapusan permanen jika dipilih; slug lama redirect 301 bila mapping tersedia. Produk sold-out tetap 200 dengan availability OutOfStock. Staging noindex dan Access/proteksi; jangan mengandalkan robots sebagai security.

Metadata: title/description unik, canonical self-reference absolut, og:title/description/image/url, Product/Offer (IDR, harga nyata, availability, URL, image), BreadcrumbList, Organization pada konteks yang sesuai. Rating hanya ketika P1 data valid. Sitemap hanya URL indexable 200; lastmod berdasarkan perubahan konten aktual. Sitemap paginasi/index jika diperlukan. Search Console setelah domain resmi. PWA fase P1: cache hanya shell/aset publik; service worker tidak menyimpan API privat, checkout atau riwayat; offline action dilarang dan diberi pesan.

## 10. Environment dan konfigurasi

| Resource | Local | Staging | Production |
|---|---|---|---|
| Astro Worker | local dev | pasar-web-staging | pasar-web |
| Rust Worker | local dev | pasar-api-staging | pasar-api |
| D1 | local emulator | pasar-d1-staging | pasar-d1 |
| R2 | local / sandbox | pasar-media-staging + quarantine | pasar-media + quarantine |
| Auth | emulator/test project | test project | dedicated prod project |
| Host | localhost | protected staging URL | domain resmi setelah approval |

Binding logical: `MARKET_API` pada web; `DB`, `MEDIA_QUARANTINE`, `MEDIA_PUBLIC` pada API. Vars `APP_ORIGIN`, `VILLAGE_SLUG`, `ENVIRONMENT`, `IDENTITY_ISSUER`, `IDENTITY_AUDIENCE`, `MEDIA_BASE_URL`. Secrets `QUOTE_SIGNING_KEY` bila token signed, `CSRF_SIGNING_KEY` bila desain menggunakan HMAC, credential provider jika diperlukan. Jangan menganggap semua secret wajib sebelum desain final; tidak ada value contoh yang dapat dipakai production. Pin compatibility date per environment setelah smoke test.

Tooling: gunakan scaffold resmi Astro Cloudflare + Svelte dan workers-rs. Pilih satu CLI konsisten per repo (Cloudflare `cf` untuk proyek baru jika mendukung Rust build dan adapter yang dipilih; Wrangler jika scaffold/integrasi memerlukannya). Dokumentasikan keputusan M0 dan gunakan official config sesuai tool/version; jangan menggabungkan dua config deployment yang bersaing. Spike local service bindings + D1, lalu remote staging untuk memastikan emulator tidak menutupi masalah. Tidak ada perintah deploy aktual dalam dokumen ini.

## 11. CI/CD, migrasi dan operasi

1. Pull request: lint Astro/TS/Svelte, `cargo fmt --check`, clippy, domain tests, build WASM, build web, OpenAPI contract, migration fresh + upgrade test, browser tests. Secret scanning, dependency audit dan artifact size gate.
2. Staging: apply additive migration ke DB staging, deploy API kompatibel, deploy web, smoke tests dan concurrent order test dengan seed fiktif. Staging resource tidak boleh binding production. Remote test sebelum menganggap integrasi siap.
3. Production: manual approval, backup/time travel bookmark dan catatan schema, migration expand-contract, deploy API lalu web, smoke public/authorized test yang tidak membuat order nyata, monitor. SID link ditambahkan terakhir setelah persetujuan; rollback link mudah.
4. Rollback code ke versi sebelumnya hanya jika schema kompatibel. D1 restore bukan rollback code dan dapat menghilangkan transaksi baru; prosedur freeze writes, export, rekonsiliasi dan approval operator. Uji restore pada staging; tidak melakukan restore production sembarangan.
5. Backup: scheduled export dengan akses terbatas dan retensi disetujui, Time Travel sesuai plan; simpan backup off-environment jika diperlukan, enkripsi dan uji pemulihan. R2 backup/versioning strategy terpisah. Target usulan RPO ≤24 jam dan RTO ≤4 jam harus divalidasi; bukan jaminan Cloudflare.

Log terstruktur `request_id`, route, status, elapsed, CPU bila tersedia, DB meta rows, order correlation ID (tanpa PII), environment. Alert error spike, quota 60/80/90%, DB size, backlog expiry, failed image uploads, login failures. Error 503 dengan retry wajar; checkout tidak auto retry dengan key baru. Scheduled jobs bounded. Support runbook: cek request ID, status order, event/movement, cek idempotency, tidak langsung mengedit tabel manual. Incident severity dan kontak operator didokumentasikan sebelum pilot.

## 12. Kapasitas dan biaya

Baseline free tier dari dokumentasi Cloudflare diperiksa 17 Desember 2026: Workers 100.000 request/hari dan 10 ms CPU/invocation; D1 5 juta rows read/hari, 100 ribu rows written/hari, 500 MB per DB, 5 GB total akun; R2 Standard 10 GB-month storage, 1 juta Class A dan 10 juta Class B per bulan dalam free tier. Aset statis yang dilayani langsung gratis; SSR/API dan cache Worker mengikuti metering. Verifikasi ulang saat deploy, termasuk cakupan akun bersama SID/produk lain, service binding metering dan limits D1 batch. R2 dapat memerlukan aktivasi billing; harga di luar free tier dapat berubah (Cloudflare mengumumkan kenaikan harga storage Standard pada 2027). Jangan menjanjikan biaya nol.

Contoh simulasi, bukan hasil load test: 500 pengunjung/hari × 12 request dinamis = 6.000 request publik, belum termasuk API internal/SSR/penjual/job. 50 order/hari × 40 rows written (asumsi termasuk index) = 2.000 rows + aktivitas katalog/session. 2.000 produk × 3 foto × 150 KB ≈ 0,9 GB, belum thumbnail/backup. Ukur dari metrics nyata. DB storage target warning 300 MB, review 400 MB; limit sebenarnya sesuai plan. Upgrade plan lebih dulu jika CPU/auth/traffic melebihi free. Jika sustained write contention, kebutuhan transaksi interaktif, atau batas database single instance menghambat, evaluasi PostgreSQL eksternal/Hyperdrive dengan kompatibilitas Rust-WASM. Repository adapter membantu migrasi, tetapi SQL, trigger, index, transaction semantics dan data tetap perlu dipindah/diuji.

## 13. Test matrix dan urutan kerja agent

| Layer | Uji wajib |
|---|---|
| Domain Rust | Money overflow, qty, valid transitions, role rules, fee, deadline |
| D1 integration | Fresh/upgrade migration, FK, triggers, batch rollback, concurrent last stock, cancellation replay, tenant scope |
| API | Auth invalid, CSRF, IDOR, price conflict, pagination, idempotency, upload invalid, quota/timeout |
| Web | 360px mobile, keyboard, slow network, back navigation, cart resume, validation, no duplicate submit |
| SEO | curl raw HTML tanpa JS, canonical, sitemap, schema validator, 404/410, noindex private/staging |
| Operational | Staging restore, rollback compatible, logs redaction, alert thresholds, CPU and bundle size |

Checklist milestone: M0 prove stack + identity + media + CPU; M1 contracts/schema/auth; M2 catalog & SEO; M3 transactional paths (uji concurrency sebelum UI checkout dianggap siap); M4 hardening, support/admin, data policy; M5 pilot. Setiap PR mencatat test aktual, unresolved issue, migration impact dan screenshot UI bila relevan. Jangan tandai lulus dari mock saja. Jangan menyentuh SID production, database atau domain tanpa permintaan eksplisit.

## 14. Referensi teknis resmi

Diakses/diperiksa 17 Desember 2026; cek versi terbaru kembali saat implementasi.

- Rust Workers: https://developers.cloudflare.com/workers/languages/rust/ dan https://github.com/cloudflare/workers-rs
- Astro Cloudflare: https://docs.astro.build/en/guides/integrations-guide/cloudflare/
- Workers Static Assets: https://developers.cloudflare.com/workers/static-assets/ dan https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/
- D1 batch / Sessions: https://developers.cloudflare.com/d1/worker-api/d1-database/ dan https://developers.cloudflare.com/d1/best-practices/read-replication/
- D1 limits/pricing: https://developers.cloudflare.com/d1/platform/limits/ dan https://developers.cloudflare.com/d1/platform/pricing/
- Workers pricing: https://developers.cloudflare.com/workers/platform/pricing/
- R2 pricing: https://developers.cloudflare.com/r2/pricing/ dan https://developers.cloudflare.com/changelog/post/2026-12-08-r2-pricing-update/
- Google OIDC: https://developers.google.com/identity/openid-connect/openid-connect
- Google ecommerce SEO: https://developers.google.com/search/docs/specialty/ecommerce dan https://developers.google.com/search/docs/specialty/ecommerce/designing-a-url-structure-for-ecommerce-sites
- Product structured data: https://developers.google.com/search/docs/appearance/structured-data/merchant-listing

**Batas dokumen:** bukan codebase, SQL migration lengkap atau deployment yang sudah diuji. Kompatibilitas crate, provider auth, pipeline image, konfigurasi CLI, quota shared account, concurrency aktual, dan cost harus dibuktikan M0/staging. Tidak ada resource cloud dibuat.
