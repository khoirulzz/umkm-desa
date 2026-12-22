-- One measured direction only. Existing store prices are independent snapshots.
CREATE TABLE direct_routes (
  village_id TEXT NOT NULL,
  origin_id TEXT NOT NULL,
  destination_id TEXT NOT NULL,
  road_m INTEGER NOT NULL CHECK (road_m BETWEEN 100 AND 100000),
  travel_min INTEGER NOT NULL CHECK (travel_min BETWEEN 1 AND 360),
  revision TEXT NOT NULL,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (village_id, origin_id, destination_id),
  FOREIGN KEY (village_id, origin_id) REFERENCES areas(village_id, id),
  FOREIGN KEY (village_id, destination_id) REFERENCES areas(village_id, id),
  CHECK (origin_id <> destination_id)
);
