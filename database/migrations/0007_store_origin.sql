ALTER TABLE stores ADD COLUMN origin_area_id TEXT REFERENCES areas(id);
ALTER TABLE store_delivery ADD COLUMN via_center INTEGER NOT NULL DEFAULT 0 CHECK (via_center IN (0,1));

-- The source contains center-to-area legs only. Reverse the origin leg
-- assuming equal return time. Round sub-minute travel up for billing units.
CREATE VIEW lambanggelun_routes AS
WITH legs AS (
  SELECT id, village_id, parent_area_id, bps_code, reference_road_m AS meters,
         CASE WHEN reference_road_m = 0 THEN 0
              WHEN reference_road_m < 100 THEN 1
              ELSE reference_travel_min END AS minutes
  FROM areas WHERE active = 1 AND reference_road_m IS NOT NULL
)
SELECT src.id AS origin_id, dst.id AS destination_id,
       max(100, src.meters + dst.meters) AS road_m,
       src.minutes + dst.minutes AS travel_min
FROM legs src
JOIN areas center ON center.id = src.parent_area_id AND center.bps_code = '3326020013'
JOIN legs dst ON dst.village_id = src.village_id AND dst.id <> src.id
WHERE src.minutes IS NOT NULL AND dst.minutes IS NOT NULL;
