ALTER TABLE areas ADD COLUMN bps_code TEXT;
ALTER TABLE areas ADD COLUMN latitude REAL;
ALTER TABLE areas ADD COLUMN longitude REAL;
ALTER TABLE store_delivery ADD COLUMN road_m INTEGER CHECK (road_m BETWEEN 100 AND 100000);
ALTER TABLE store_delivery ADD COLUMN travel_min INTEGER CHECK (travel_min BETWEEN 1 AND 360);
ALTER TABLE store_delivery ADD COLUMN per_km_idr INTEGER NOT NULL DEFAULT 0 CHECK (per_km_idr BETWEEN 0 AND 100000);
ALTER TABLE store_delivery ADD COLUMN per_min_idr INTEGER NOT NULL DEFAULT 0 CHECK (per_min_idr BETWEEN 0 AND 10000);
ALTER TABLE orders ADD COLUMN delivery_latitude REAL;
ALTER TABLE orders ADD COLUMN delivery_longitude REAL;

-- BPS Kabupaten Pekalongan, Kecamatan Paninggaran Dalam Angka 2024.
-- OpenAdminData supplies approximate reference points for the village map.
-- Reference points never determine delivery distance.
INSERT INTO areas (id, village_id, name, active, bps_code, latitude, longitude) VALUES
 ('bps-3326020001', 'lambanggelun', 'Werdi', 1, '3326020001', -7.155, 109.542),
 ('bps-3326020002', 'lambanggelun', 'Winduaji', 1, '3326020002', -7.164, 109.56),
 ('bps-3326020003', 'lambanggelun', 'Krandegan', 1, '3326020003', -7.174, 109.566),
 ('bps-3326020004', 'lambanggelun', 'Lumeneng', 1, '3326020004', -7.191, 109.587),
 ('bps-3326020005', 'lambanggelun', 'Tanggeran', 1, '3326020005', -7.188, 109.601),
 ('bps-3326020006', 'lambanggelun', 'Kaliboja', 1, '3326020006', -7.198, 109.607),
 ('bps-3326020007', 'lambanggelun', 'Kaliombo', 1, '3326020007', -7.182, 109.619),
 ('bps-3326020008', 'lambanggelun', 'Botosari', 1, '3326020008', -7.169, 109.622),
 ('bps-3326020009', 'lambanggelun', 'Sawangan', 1, '3326020009', -7.173, 109.601),
 ('bps-3326020010', 'lambanggelun', 'Paninggaran', 1, '3326020010', -7.155, 109.593),
 ('bps-3326020011', 'lambanggelun', 'Domiyang', 1, '3326020011', -7.153, 109.572),
 ('bps-3326020012', 'lambanggelun', 'Notogiwang', 1, '3326020012', -7.139, 109.542),
 ('bps-3326020013', 'lambanggelun', 'Lambanggelun', 1, '3326020013', -7.12, 109.563),
 ('bps-3326020014', 'lambanggelun', 'Tenogo', 1, '3326020014', -7.13, 109.587),
 ('bps-3326020015', 'lambanggelun', 'Bedagung', 1, '3326020015', -7.139, 109.61)
ON CONFLICT(village_id, name) DO UPDATE SET
  bps_code = excluded.bps_code, latitude = excluded.latitude, longitude = excluded.longitude;

CREATE VIEW store_delivery_rates AS
SELECT d.*, CASE WHEN road_m IS NULL THEN fee_idr
  ELSE min(1000000000, ((fee_idr + (road_m * per_km_idr + 999) / 1000
    + travel_min * per_min_idr + 499) / 500) * 500)
  END AS effective_fee_idr
FROM store_delivery d;

DROP TRIGGER guard_order_insert;
CREATE TRIGGER guard_order_insert BEFORE INSERT ON orders BEGIN
  SELECT CASE WHEN NOT EXISTS (
    SELECT 1 FROM stores s WHERE s.id=NEW.store_id AND s.village_id=NEW.village_id
      AND s.status='active' AND s.name=NEW.store_name_snapshot
      AND ((NEW.fulfillment='pickup' AND s.pickup=1 AND NEW.pickup_instructions_snapshot IS s.pickup_instructions)
       OR (NEW.fulfillment='delivery' AND EXISTS (
          SELECT 1 FROM store_delivery_rates d JOIN areas a ON a.id=d.area_id
          WHERE d.store_id=s.id AND d.area_id=NEW.area_id AND d.active=1 AND a.active=1
            AND a.name=NEW.area_name_snapshot AND d.effective_fee_idr=NEW.delivery_fee_idr
       )))
  ) THEN RAISE(ABORT,'FULFILLMENT_CONFLICT') END;
END;
