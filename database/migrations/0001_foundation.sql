CREATE TABLE villages (id TEXT PRIMARY KEY, slug TEXT NOT NULL UNIQUE, name TEXT NOT NULL);
CREATE TABLE users (
  id TEXT PRIMARY KEY, display_name TEXT NOT NULL, phone_private TEXT,
  status TEXT NOT NULL DEFAULT 'active' CHECK(status IN ('active','blocked'))
);
CREATE TABLE identities (
  issuer TEXT NOT NULL, subject TEXT NOT NULL, user_id TEXT NOT NULL REFERENCES users,
  PRIMARY KEY(issuer,subject)
);
CREATE TABLE village_roles (
  village_id TEXT NOT NULL REFERENCES villages, user_id TEXT NOT NULL REFERENCES users,
  role TEXT NOT NULL CHECK(role IN ('admin')), PRIMARY KEY(village_id,user_id,role)
);
CREATE TABLE sessions (
  token_hash TEXT PRIMARY KEY, user_id TEXT NOT NULL REFERENCES users, csrf_token_hash TEXT NOT NULL,
  expires_at INTEGER NOT NULL, revoked_at INTEGER
);
CREATE INDEX sessions_expiry ON sessions(expires_at);
CREATE TABLE stores (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL REFERENCES villages, owner_id TEXT NOT NULL REFERENCES users,
  slug TEXT NOT NULL, name TEXT NOT NULL, description TEXT NOT NULL, public_contact TEXT,
  public_location TEXT NOT NULL, pickup INTEGER NOT NULL CHECK(pickup IN (0,1)), pickup_instructions TEXT,
  status TEXT NOT NULL CHECK(status IN ('pending','active','rejected','suspended')),
  reason TEXT, version INTEGER NOT NULL DEFAULT 1, updated_at INTEGER NOT NULL, created_at INTEGER NOT NULL,
  UNIQUE(village_id,id), UNIQUE(village_id,slug), UNIQUE(village_id,owner_id)
);
CREATE INDEX stores_listing ON stores(village_id,status,created_at,id);
CREATE TABLE store_members (
  store_id TEXT NOT NULL REFERENCES stores, user_id TEXT NOT NULL REFERENCES users,
  role TEXT NOT NULL CHECK(role = 'owner'), PRIMARY KEY(store_id,user_id)
);
CREATE TABLE store_reviews (
  id TEXT PRIMARY KEY, store_id TEXT NOT NULL REFERENCES stores, actor_id TEXT NOT NULL REFERENCES users,
  decision TEXT NOT NULL, reason TEXT, created_at INTEGER NOT NULL
);
CREATE TABLE areas (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL REFERENCES villages, name TEXT NOT NULL,
  active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0,1)), UNIQUE(village_id,id), UNIQUE(village_id,name)
);
CREATE TABLE store_delivery (
  village_id TEXT NOT NULL, store_id TEXT NOT NULL, area_id TEXT NOT NULL,
  fee_idr INTEGER NOT NULL CHECK(fee_idr BETWEEN 0 AND 1000000000),
  active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0,1)), PRIMARY KEY(store_id,area_id),
  FOREIGN KEY(village_id,store_id) REFERENCES stores(village_id,id),
  FOREIGN KEY(village_id,area_id) REFERENCES areas(village_id,id)
);
CREATE TABLE categories (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL REFERENCES villages, slug TEXT NOT NULL, name TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0, active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0,1)),
  UNIQUE(village_id,id), UNIQUE(village_id,slug)
);
CREATE TABLE products (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL, store_id TEXT NOT NULL, category_id TEXT NOT NULL,
  slug TEXT NOT NULL, name TEXT NOT NULL, description TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'draft'
    CHECK(status IN ('draft','published','archived','blocked')),
  reason TEXT, version INTEGER NOT NULL DEFAULT 1, updated_at INTEGER NOT NULL, created_at INTEGER NOT NULL,
  UNIQUE(village_id,slug), UNIQUE(id,store_id),
  FOREIGN KEY(village_id,store_id) REFERENCES stores(village_id,id),
  FOREIGN KEY(village_id,category_id) REFERENCES categories(village_id,id)
);
CREATE INDEX products_catalog ON products(village_id,status,category_id,created_at,id);
CREATE INDEX products_store ON products(store_id,status,created_at,id);
CREATE TABLE product_variants (
  id TEXT PRIMARY KEY, product_id TEXT NOT NULL REFERENCES products, label TEXT NOT NULL,
  price_idr INTEGER NOT NULL CHECK(price_idr BETWEEN 1 AND 1000000000),
  available_stock INTEGER NOT NULL CHECK(available_stock BETWEEN 0 AND 2147483647),
  active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0,1)), version INTEGER NOT NULL DEFAULT 1
);
CREATE UNIQUE INDEX variant_active_label ON product_variants(product_id,label COLLATE NOCASE) WHERE active=1;
CREATE INDEX variants_product ON product_variants(product_id,active);
CREATE TABLE media_objects (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL, store_id TEXT NOT NULL, object_key TEXT NOT NULL UNIQUE,
  state TEXT NOT NULL CHECK(state IN ('staging','published','orphan')),
  content_type TEXT NOT NULL, bytes INTEGER NOT NULL CHECK(bytes > 0), checksum TEXT NOT NULL,
  expires_at INTEGER, UNIQUE(id,store_id),
  FOREIGN KEY(village_id,store_id) REFERENCES stores(village_id,id)
);
CREATE TABLE product_images (
  product_id TEXT NOT NULL, media_id TEXT NOT NULL, store_id TEXT NOT NULL,
  position INTEGER NOT NULL CHECK(position BETWEEN 0 AND 4), alt_text TEXT NOT NULL,
  PRIMARY KEY(product_id,position), UNIQUE(product_id,media_id),
  FOREIGN KEY(product_id,store_id) REFERENCES products(id,store_id),
  FOREIGN KEY(media_id,store_id) REFERENCES media_objects(id,store_id)
);
CREATE INDEX images_media ON product_images(media_id);
CREATE TABLE notifications (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL REFERENCES villages, user_id TEXT NOT NULL REFERENCES users,
  event_key TEXT NOT NULL, kind TEXT NOT NULL, resource_id TEXT NOT NULL,
  read_at INTEGER, created_at INTEGER NOT NULL, UNIQUE(user_id,event_key)
);
CREATE INDEX notifications_inbox ON notifications(user_id,read_at,created_at,id);
CREATE TABLE reports (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL REFERENCES villages, reporter_id TEXT NOT NULL REFERENCES users,
  target_type TEXT NOT NULL CHECK(target_type IN ('product','store','order','general')),
  target_id TEXT, description TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'open'
    CHECK(status IN ('open','reviewing','resolved')), resolution TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
);
CREATE INDEX reports_queue ON reports(village_id,status,created_at);
CREATE TABLE audit_logs (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL REFERENCES villages, actor_id TEXT NOT NULL REFERENCES users,
  action TEXT NOT NULL, entity_type TEXT NOT NULL, entity_id TEXT NOT NULL, request_id TEXT NOT NULL,
  reason TEXT, created_at INTEGER NOT NULL
);
CREATE INDEX audit_village ON audit_logs(village_id,created_at,id);
INSERT INTO villages VALUES ('lambanggelun','lambanggelun','Desa Lambanggelun');
INSERT INTO categories (id,village_id,slug,name,sort_order) VALUES
  ('makanan','lambanggelun','makanan','Makanan',1),
  ('minuman','lambanggelun','minuman','Minuman',2),
  ('sembako','lambanggelun','sembako','Sembako',3),
  ('pertanian','lambanggelun','pertanian','Pertanian',4),
  ('fashion','lambanggelun','fashion','Fashion',5),
  ('kerajinan','lambanggelun','kerajinan','Kerajinan',6);
