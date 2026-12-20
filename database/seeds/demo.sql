-- Data fiktif. Gunakan hanya pada D1 lokal atau staging yang dilindungi.
INSERT OR IGNORE INTO users (id,display_name) VALUES ('demo-seller-1','Pemilik Toko Uji'),('demo-seller-2','Pemilik Toko Uji Dua');
INSERT OR IGNORE INTO stores (id,village_id,owner_id,slug,name,description,public_location,pickup,pickup_instructions,status,updated_at,created_at) VALUES
 ('demo-store-1','lambanggelun','demo-seller-1','dapur-melati','Dapur Melati','Camilan rumahan untuk teman minum teh.','Lambanggelun',1,'Sepakati jam pengambilan setelah toko menerima pesanan.','active',1797000000000,1797000000000),
 ('demo-store-2','lambanggelun','demo-seller-2','kebun-sari','Kebun Sari','Hasil kebun dan bahan dapur untuk kebutuhan sehari-hari.','Lambanggelun',1,'Hubungi toko melalui bantuan jika perlu menyesuaikan jam ambil.','active',1797000000000,1797000000000);
INSERT OR IGNORE INTO areas(id,village_id,name,active) VALUES ('demo-area','lambanggelun','Area uji Lambanggelun',1);
INSERT OR IGNORE INTO store_delivery(village_id,store_id,area_id,fee_idr,active) VALUES ('lambanggelun','demo-store-1','demo-area',3000,1);
INSERT OR IGNORE INTO products (id,village_id,store_id,category_id,slug,name,description,status,created_at,updated_at) VALUES
 ('demo-product-1','lambanggelun','demo-store-1','makanan','keripik-singkong','Keripik Singkong','Keripik singkong renyah kemasan 150 g. Pilih rasa original atau pedas.','published',1797000000004,1797000000004),
 ('demo-product-2','lambanggelun','demo-store-1','minuman','kopi-bubuk-desa','Kopi Bubuk Desa','Kopi bubuk untuk seduh tubruk, isi 100 g.','published',1797000000003,1797000000003),
 ('demo-product-3','lambanggelun','demo-store-2','sembako','beras-lokal','Beras Lokal','Beras putih kemasan 1 kg untuk kebutuhan sehari-hari.','published',1797000000002,1797000000002),
 ('demo-product-4','lambanggelun','demo-store-2','pertanian','pisang-kepok','Pisang Kepok','Pisang kepok, cocok direbus atau digoreng. Harga per sisir.','published',1797000000001,1797000000001);
INSERT OR IGNORE INTO product_variants (id,product_id,label,price_idr,available_stock) VALUES
 ('demo-var-1','demo-product-1','Original',8000,16),('demo-var-2','demo-product-1','Pedas',9000,8),
 ('demo-var-3','demo-product-2','100 g',15000,12),('demo-var-4','demo-product-3','1 kg',14000,7),
 ('demo-var-5','demo-product-4','1 sisir',12000,0);
