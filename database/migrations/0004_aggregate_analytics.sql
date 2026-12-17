CREATE TABLE daily_events (
  village_id TEXT NOT NULL REFERENCES villages,
  day_wib TEXT NOT NULL,
  event TEXT NOT NULL CHECK(event IN (
    'catalog_view','product_view','cart_add','checkout_start',
    'order_created','order_completed','seller_application_submitted','product_published'
  )),
  count INTEGER NOT NULL CHECK(count>0),
  PRIMARY KEY(village_id,day_wib,event)
);

CREATE TRIGGER aggregate_order_created AFTER INSERT ON payments BEGIN
  INSERT INTO daily_events SELECT village_id,date(created_at/1000,'unixepoch','+7 hours'),'order_created',1 FROM orders WHERE id=NEW.order_id
    ON CONFLICT(village_id,day_wib,event) DO UPDATE SET count=count+1;
END;

CREATE TRIGGER aggregate_order_completed AFTER UPDATE OF status ON orders WHEN NEW.status='completed' BEGIN
  INSERT INTO daily_events VALUES(NEW.village_id,date(NEW.updated_at/1000,'unixepoch','+7 hours'),'order_completed',1)
    ON CONFLICT(village_id,day_wib,event) DO UPDATE SET count=count+1;
END;

CREATE TRIGGER aggregate_store_application AFTER INSERT ON stores WHEN NEW.status='pending' BEGIN
  INSERT INTO daily_events VALUES(NEW.village_id,date(NEW.updated_at/1000,'unixepoch','+7 hours'),'seller_application_submitted',1)
    ON CONFLICT(village_id,day_wib,event) DO UPDATE SET count=count+1;
END;

CREATE TRIGGER aggregate_store_reapplication AFTER UPDATE OF status ON stores WHEN OLD.status='rejected' AND NEW.status='pending' BEGIN
  INSERT INTO daily_events VALUES(NEW.village_id,date(NEW.updated_at/1000,'unixepoch','+7 hours'),'seller_application_submitted',1)
    ON CONFLICT(village_id,day_wib,event) DO UPDATE SET count=count+1;
END;

CREATE TRIGGER aggregate_product_published AFTER UPDATE OF status ON products WHEN OLD.status<>'published' AND NEW.status='published' BEGIN
  INSERT INTO daily_events VALUES(NEW.village_id,date(NEW.updated_at/1000,'unixepoch','+7 hours'),'product_published',1)
    ON CONFLICT(village_id,day_wib,event) DO UPDATE SET count=count+1;
END;
