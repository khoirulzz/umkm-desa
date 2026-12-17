CREATE TABLE write_guards (
  id TEXT PRIMARY KEY, matched INTEGER NOT NULL CHECK(matched=1)
);
CREATE TRIGGER inventory_adjust AFTER INSERT ON inventory_movements WHEN NEW.kind='adjust' BEGIN
  UPDATE product_variants SET available_stock=available_stock+NEW.delta,version=version+1
    WHERE id=NEW.variant_id AND available_stock+NEW.delta>=0;
  SELECT CASE WHEN changes()<>1 THEN RAISE(ABORT,'STOCK_CONFLICT') END;
END;
CREATE TRIGGER notify_application_create AFTER INSERT ON stores WHEN NEW.status='pending' BEGIN
  INSERT INTO store_members VALUES (NEW.id,NEW.owner_id,'owner');
  INSERT INTO notifications(id,village_id,user_id,event_key,kind,resource_id,created_at)
    SELECT NEW.id||':application:1:'||user_id,NEW.village_id,user_id,NEW.id||':application:1','store_application',NEW.id,NEW.updated_at
    FROM village_roles WHERE village_id=NEW.village_id AND role='admin';
END;
CREATE TRIGGER notify_store_status AFTER UPDATE OF status ON stores WHEN OLD.status<>NEW.status BEGIN
  INSERT INTO notifications(id,village_id,user_id,event_key,kind,resource_id,created_at)
    VALUES (NEW.id||':status:'||NEW.version,NEW.village_id,NEW.owner_id,NEW.id||':status:'||NEW.version,'store_'||NEW.status,NEW.id,NEW.updated_at);
  INSERT INTO notifications(id,village_id,user_id,event_key,kind,resource_id,created_at)
    SELECT NEW.id||':application:'||NEW.version||':'||user_id,NEW.village_id,user_id,NEW.id||':application:'||NEW.version,'store_application',NEW.id,NEW.updated_at
    FROM village_roles WHERE village_id=NEW.village_id AND role='admin' AND NEW.status='pending';
END;
