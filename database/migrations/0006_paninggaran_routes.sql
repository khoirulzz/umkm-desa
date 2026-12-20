-- Referensi dari Dokumentasi Desa Dusun Paninggaran Jarak Lambanggelun,
-- tabel 2 dan 3, Desember 2026. Rute dari pusat Desa Lambanggelun.
-- Jarak referensi tidak mengubah tarif atau jangkauan aktif toko.
ALTER TABLE areas ADD COLUMN kemendagri_code TEXT;
ALTER TABLE areas ADD COLUMN parent_area_id TEXT REFERENCES areas(id);
ALTER TABLE areas ADD COLUMN reference_road_m INTEGER CHECK (reference_road_m >= 0);
ALTER TABLE areas ADD COLUMN reference_travel_min INTEGER CHECK (reference_travel_min > 0);

WITH villages(name, code, meters, minutes) AS (VALUES
  ('Lambanggelun', '33.26.02.2013', 0, NULL),
  ('Tenogo', '33.26.02.2014', 4300, 10),
  ('Notogiwang', '33.26.02.2012', 4800, 14),
  ('Domiyang', '33.26.02.2011', 7200, 16),
  ('Bedagung', '33.26.02.2015', 8200, 21),
  ('Paninggaran', '33.26.02.2010', 10200, 21),
  ('Krandegan', '33.26.02.2003', 11100, 23),
  ('Sawangan', '33.26.02.2009', 12100, 26),
  ('Winduaji', '33.26.02.2002', 12600, 27),
  ('Lumeneng', '33.26.02.2004', 12600, 30),
  ('Werdi', '33.26.02.2001', 14900, 32),
  ('Kaliombo', '33.26.02.2007', 15700, 32),
  ('Tanggeran', '33.26.02.2005', 17000, 36),
  ('Botosari', '33.26.02.2008', 17200, 38),
  ('Kaliboja', '33.26.02.2006', 18700, 39)
)
UPDATE areas
SET (kemendagri_code, reference_road_m, reference_travel_min) = (
  SELECT code, meters, minutes FROM villages WHERE villages.name = areas.name
)
WHERE village_id = 'lambanggelun' AND bps_code IS NOT NULL
  AND name IN (SELECT name FROM villages);

WITH hamlets(id, village_name, hamlet_name, meters, minutes) AS (VALUES
  ('dusun-bedagung-bedagung', 'Bedagung', 'Bedagung', 8200, 21),
  ('dusun-bedagung-sijaha', 'Bedagung', 'Sijaha', 11500, 32),
  ('dusun-bedagung-bulupitu', 'Bedagung', 'Bulupitu', 12900, 36),
  ('dusun-botosari-karanggondang', 'Botosari', 'Karanggondang', 13500, 31),
  ('dusun-botosari-kauman', 'Botosari', 'Kauman', 13800, 32),
  ('dusun-botosari-gunung', 'Botosari', 'Gunung', 15900, 33),
  ('dusun-botosari-karang-nangka', 'Botosari', 'Karang Nangka', 16500, 35),
  ('dusun-botosari-gunungsurat', 'Botosari', 'Gunungsurat', 20300, 47),
  ('dusun-botosari-botosari-barat', 'Botosari', 'Botosari Barat', NULL, NULL),
  ('dusun-botosari-botosari-timur', 'Botosari', 'Botosari Timur', NULL, NULL),
  ('dusun-botosari-karangtengah', 'Botosari', 'Karangtengah', NULL, NULL),
  ('dusun-botosari-blanding', 'Botosari', 'Blanding', NULL, NULL),
  ('dusun-botosari-sijambu', 'Botosari', 'Sijambu', NULL, NULL),
  ('dusun-botosari-keturan', 'Botosari', 'Keturan', NULL, NULL),
  ('dusun-domiyang-kramat', 'Domiyang', 'Kramat', 6700, 15),
  ('dusun-domiyang-tumiyang', 'Domiyang', 'Tumiyang', 7100, 15),
  ('dusun-domiyang-sedayu', 'Domiyang', 'Sedayu', 7100, 16),
  ('dusun-domiyang-pejarakan', 'Domiyang', 'Pejarakan', 7900, 19),
  ('dusun-domiyang-madendo', 'Domiyang', 'Madendo', 8000, 17),
  ('dusun-kaliboja-kaligenteng', 'Kaliboja', 'Kaligenteng', 17700, 35),
  ('dusun-kaliboja-semboja-barat', 'Kaliboja', 'Semboja Barat', 18000, 36),
  ('dusun-kaliboja-silemud', 'Kaliboja', 'Silemud', 18800, 40),
  ('dusun-kaliboja-semboja-timur', 'Kaliboja', 'Semboja Timur', 20600, 40),
  ('dusun-kaliombo-simparsari', 'Kaliombo', 'Simparsari', 14400, 29),
  ('dusun-kaliombo-kaliombo', 'Kaliombo', 'Kaliombo', 15700, 32),
  ('dusun-kaliombo-jaladara', 'Kaliombo', 'Jaladara', 15800, 32),
  ('dusun-kaliombo-donosari', 'Kaliombo', 'Donosari', 17100, 37),
  ('dusun-krandegan-tarbu', 'Krandegan', 'Tarbu', 10100, 21),
  ('dusun-lambanggelun-panumbangan', 'Lambanggelun', 'Panumbangan', 78, NULL),
  ('dusun-lambanggelun-simendem', 'Lambanggelun', 'Simendem', 1200, 3),
  ('dusun-lambanggelun-dlimas', 'Lambanggelun', 'Dlimas', 1800, 5),
  ('dusun-lambanggelun-sasak', 'Lambanggelun', 'Sasak', 2300, 6),
  ('dusun-lambanggelun-bojongireng', 'Lambanggelun', 'Bojongireng', 3100, 7),
  ('dusun-lambanggelun-mandelun', 'Lambanggelun', 'Mandelun', 3100, 8),
  ('dusun-lambanggelun-silereng', 'Lambanggelun', 'Silereng', NULL, NULL),
  ('dusun-lambanggelun-sengang', 'Lambanggelun', 'Sengang', NULL, NULL),
  ('dusun-lumeneng-sumingkir', 'Lumeneng', 'Sumingkir', 11000, 25),
  ('dusun-lumeneng-kaliwisnu', 'Lumeneng', 'Kaliwisnu', 12300, 29),
  ('dusun-lumeneng-sikembang', 'Lumeneng', 'Sikembang', 12700, 31),
  ('dusun-notogiwang-rowadi', 'Notogiwang', 'Rowadi', 4300, 12),
  ('dusun-notogiwang-notowarih-atas', 'Notogiwang', 'Notowarih Atas', 6100, 17),
  ('dusun-notogiwang-losari', 'Notogiwang', 'Losari', 6500, 18),
  ('dusun-notogiwang-notowarih-bawah', 'Notogiwang', 'Notowarih Bawah', NULL, NULL),
  ('dusun-notogiwang-sitisuk', 'Notogiwang', 'Sitisuk', NULL, NULL),
  ('dusun-paninggaran-godang', 'Paninggaran', 'Godang', 8900, 18),
  ('dusun-paninggaran-sijambu', 'Paninggaran', 'Sijambu', 9900, 20),
  ('dusun-paninggaran-kauman', 'Paninggaran', 'Kauman', 10000, 20),
  ('dusun-paninggaran-besuki', 'Paninggaran', 'Besuki', 12100, 25),
  ('dusun-paninggaran-cokrah', 'Paninggaran', 'Cokrah', NULL, NULL),
  ('dusun-paninggaran-krajan', 'Paninggaran', 'Krajan', NULL, NULL),
  ('dusun-sawangan-sikele', 'Sawangan', 'Sikele', 11300, 23),
  ('dusun-sawangan-kembang', 'Sawangan', 'Kembang', 12200, 26),
  ('dusun-sawangan-kauman', 'Sawangan', 'Kauman', NULL, NULL),
  ('dusun-sawangan-sidomaju', 'Sawangan', 'Sidomaju', NULL, NULL),
  ('dusun-sawangan-tengah', 'Sawangan', 'Tengah', NULL, NULL),
  ('dusun-tanggeran-tamansari', 'Tanggeran', 'Tamansari', 13000, 32),
  ('dusun-tanggeran-brunyah', 'Tanggeran', 'Brunyah', 16300, 33),
  ('dusun-tanggeran-jurang', 'Tanggeran', 'Jurang', NULL, NULL),
  ('dusun-tenogo-sitatah-bawah', 'Tenogo', 'Sitatah Bawah', 3900, 8),
  ('dusun-tenogo-bumiroso', 'Tenogo', 'Bumiroso', 4000, 9),
  ('dusun-tenogo-tenogo', 'Tenogo', 'Tenogo', 4300, 10),
  ('dusun-tenogo-sitatah-atas', 'Tenogo', 'Sitatah Atas', 4400, 10),
  ('dusun-tenogo-gondang', 'Tenogo', 'Gondang', 4700, 11),
  ('dusun-tenogo-laren', 'Tenogo', 'Laren', 5400, 13),
  ('dusun-tenogo-bandingan', 'Tenogo', 'Bandingan', 5600, 12),
  ('dusun-werdi-sawit', 'Werdi', 'Sawit', 14000, 30),
  ('dusun-werdi-werdi', 'Werdi', 'Werdi', 14900, 32),
  ('dusun-werdi-binangun-bawah', 'Werdi', 'Binangun Bawah', 16100, 35),
  ('dusun-werdi-binangun-atas', 'Werdi', 'Binangun Atas', 16200, 35),
  ('dusun-winduaji-simbang', 'Winduaji', 'Simbang', 11600, 24),
  ('dusun-winduaji-sidomas', 'Winduaji', 'Sidomas', 12000, 25),
  ('dusun-winduaji-plumbon', 'Winduaji', 'Plumbon', 12200, 26),
  ('dusun-winduaji-winduaji', 'Winduaji', 'Winduaji', 12600, 27)
)
INSERT INTO areas (id, village_id, name, parent_area_id, reference_road_m, reference_travel_min)
SELECT h.id, a.village_id, a.name || ' · ' || h.hamlet_name, a.id, h.meters, h.minutes
FROM hamlets h
JOIN areas a ON a.village_id = 'lambanggelun' AND a.bps_code IS NOT NULL AND a.name = h.village_name
WHERE true
ON CONFLICT(village_id, name) DO UPDATE SET
  parent_area_id = excluded.parent_area_id,
  reference_road_m = excluded.reference_road_m,
  reference_travel_min = excluded.reference_travel_min;
