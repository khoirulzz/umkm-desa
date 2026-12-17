CREATE TABLE orders (
  id TEXT PRIMARY KEY, village_id TEXT NOT NULL, store_id TEXT NOT NULL,
  buyer_id TEXT NOT NULL REFERENCES users, order_number TEXT NOT NULL,
  status TEXT NOT NULL CHECK(status IN ('pending','accepted','preparing','ready_for_pickup','out_for_delivery','completed','rejected','cancelled','expired')),
  fulfillment TEXT NOT NULL CHECK(fulfillment IN ('pickup','delivery')),
  subtotal_idr INTEGER NOT NULL CHECK(subtotal_idr > 0),
  delivery_fee_idr INTEGER NOT NULL CHECK(delivery_fee_idr >= 0),
  total_idr INTEGER NOT NULL CHECK(total_idr = subtotal_idr + delivery_fee_idr),
  expected_items INTEGER NOT NULL CHECK(expected_items BETWEEN 1 AND 10),
  recipient_name TEXT NOT NULL, recipient_phone TEXT NOT NULL, address_snapshot TEXT,
  area_id TEXT, area_name_snapshot TEXT, store_name_snapshot TEXT NOT NULL, pickup_instructions_snapshot TEXT,
  confirm_by INTEGER NOT NULL, version INTEGER NOT NULL DEFAULT 1,
  transition_actor TEXT REFERENCES users, transition_reason TEXT, transition_request_id TEXT NOT NULL,
  updated_at INTEGER NOT NULL, created_at INTEGER NOT NULL,
  UNIQUE(village_id,order_number),
  FOREIGN KEY(village_id,store_id) REFERENCES stores(village_id,id),
  FOREIGN KEY(village_id,area_id) REFERENCES areas(village_id,id),
  CHECK((fulfillment='pickup' AND area_id IS NULL AND address_snapshot IS NULL AND delivery_fee_idr=0)
    OR (fulfillment='delivery' AND area_id IS NOT NULL AND length(address_snapshot)>0))
);
CREATE INDEX orders_buyer ON orders(village_id,buyer_id,created_at,id);
CREATE INDEX orders_store ON orders(store_id,status,created_at,id);
CREATE INDEX orders_expiry ON orders(status,confirm_by,id);
CREATE TABLE order_items (
  id TEXT PRIMARY KEY, order_id TEXT NOT NULL REFERENCES orders, variant_id TEXT NOT NULL REFERENCES product_variants,
  product_name_snapshot TEXT NOT NULL, variant_label_snapshot TEXT NOT NULL,
  unit_price_idr INTEGER NOT NULL CHECK(unit_price_idr>0), quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 99),
  line_total_idr INTEGER NOT NULL CHECK(line_total_idr=unit_price_idr*quantity), UNIQUE(order_id,variant_id)
);
CREATE TABLE inventory_movements (
  id TEXT PRIMARY KEY, variant_id TEXT NOT NULL REFERENCES product_variants, order_item_id TEXT REFERENCES order_items,
  kind TEXT NOT NULL CHECK(kind IN ('reserve','release','adjust')), delta INTEGER NOT NULL CHECK(delta<>0),
  actor_id TEXT REFERENCES users, reason TEXT, request_key TEXT NOT NULL UNIQUE, created_at INTEGER NOT NULL,
  UNIQUE(order_item_id,kind)
);
CREATE INDEX movement_variant ON inventory_movements(variant_id,created_at);
CREATE TABLE payments (
  order_id TEXT PRIMARY KEY REFERENCES orders, method TEXT NOT NULL CHECK(method IN ('cash_on_delivery','cash_on_pickup')),
  amount_idr INTEGER NOT NULL CHECK(amount_idr>0), status TEXT NOT NULL CHECK(status IN ('unpaid','paid','void')), paid_at INTEGER
);
CREATE TABLE order_events (
  order_id TEXT NOT NULL REFERENCES orders, from_status TEXT, to_status TEXT NOT NULL,
  actor_id TEXT REFERENCES users, reason TEXT, event_version INTEGER NOT NULL, created_at INTEGER NOT NULL,
  PRIMARY KEY(order_id,event_version)
);
CREATE TABLE idempotency_keys (
  actor_id TEXT NOT NULL REFERENCES users, scope TEXT NOT NULL, key TEXT NOT NULL,
  request_hash TEXT NOT NULL, resource_id TEXT NOT NULL, expires_at INTEGER NOT NULL, PRIMARY KEY(actor_id,scope,key)
);
CREATE TRIGGER guard_order_insert BEFORE INSERT ON orders BEGIN
  SELECT CASE WHEN NOT EXISTS (
    SELECT 1 FROM stores s WHERE s.id=NEW.store_id AND s.village_id=NEW.village_id
      AND s.status='active' AND s.name=NEW.store_name_snapshot
      AND ((NEW.fulfillment='pickup' AND s.pickup=1 AND NEW.pickup_instructions_snapshot IS s.pickup_instructions)
       OR (NEW.fulfillment='delivery' AND EXISTS (
          SELECT 1 FROM store_delivery d JOIN areas a ON a.id=d.area_id
          WHERE d.store_id=s.id AND d.area_id=NEW.area_id AND d.active=1 AND a.active=1
            AND a.name=NEW.area_name_snapshot AND d.fee_idr=NEW.delivery_fee_idr
       )))
  ) THEN RAISE(ABORT,'FULFILLMENT_CONFLICT') END;
END;
CREATE TRIGGER reserve_on_order_item AFTER INSERT ON order_items BEGIN
  UPDATE product_variants SET available_stock=available_stock-NEW.quantity, version=version+1
   WHERE id=NEW.variant_id AND active=1 AND price_idr=NEW.unit_price_idr
     AND label=NEW.variant_label_snapshot AND available_stock>=NEW.quantity
     AND EXISTS (
       SELECT 1 FROM products p JOIN orders o ON o.id=NEW.order_id
       WHERE p.id=product_variants.product_id AND p.store_id=o.store_id AND p.village_id=o.village_id
         AND p.status='published' AND p.name=NEW.product_name_snapshot AND o.status='pending'
     );
  SELECT CASE WHEN changes()<>1 THEN RAISE(ABORT,'STOCK_OR_PRICE_CONFLICT') END;
  INSERT INTO inventory_movements
   SELECT 'reserve:'||NEW.id,NEW.variant_id,NEW.id,'reserve',-NEW.quantity,buyer_id,NULL,'reserve:'||NEW.id,created_at
   FROM orders WHERE id=NEW.order_id;
END;
CREATE TRIGGER guard_payment BEFORE INSERT ON payments BEGIN
  SELECT CASE WHEN NOT EXISTS (
    SELECT 1 FROM orders o WHERE o.id=NEW.order_id AND o.total_idr=NEW.amount_idr AND NEW.status='unpaid'
      AND NEW.method=CASE o.fulfillment WHEN 'pickup' THEN 'cash_on_pickup' ELSE 'cash_on_delivery' END
      AND o.expected_items=(SELECT count(*) FROM order_items WHERE order_id=o.id)
      AND o.subtotal_idr=(SELECT sum(line_total_idr) FROM order_items WHERE order_id=o.id)
  ) THEN RAISE(ABORT,'ORDER_TOTAL_CONFLICT') END;
END;
CREATE TRIGGER order_creation AFTER INSERT ON payments BEGIN
  INSERT INTO order_events
    SELECT id,NULL,status,buyer_id,NULL,version,created_at FROM orders WHERE id=NEW.order_id;
  INSERT INTO notifications(id,village_id,user_id,event_key,kind,resource_id,created_at)
    SELECT o.id||':new',o.village_id,s.owner_id,o.id||':new','order_new',o.id,o.created_at
    FROM orders o JOIN stores s ON s.id=o.store_id WHERE o.id=NEW.order_id;
END;
CREATE TRIGGER guard_order_transition BEFORE UPDATE OF status ON orders BEGIN
  SELECT CASE WHEN NEW.version<>OLD.version+1 OR NOT (
    (OLD.status='pending' AND NEW.status='accepted' AND NEW.updated_at<OLD.confirm_by AND EXISTS(SELECT 1 FROM stores WHERE id=OLD.store_id AND status='active'))
    OR (OLD.status='pending' AND NEW.status IN ('rejected','cancelled'))
    OR (OLD.status='pending' AND NEW.status='expired' AND NEW.updated_at>=OLD.confirm_by)
    OR (OLD.status='accepted' AND NEW.status IN ('preparing','cancelled'))
    OR (OLD.status='preparing' AND NEW.status='cancelled')
    OR (OLD.status='preparing' AND NEW.status='ready_for_pickup' AND OLD.fulfillment='pickup')
    OR (OLD.status='preparing' AND NEW.status='out_for_delivery' AND OLD.fulfillment='delivery')
    OR (OLD.status IN ('ready_for_pickup','out_for_delivery') AND NEW.status='completed')
  ) THEN RAISE(ABORT,'INVALID_TRANSITION') END;
END;
CREATE TRIGGER order_transition AFTER UPDATE OF status ON orders BEGIN
  INSERT INTO order_events VALUES (NEW.id,OLD.status,NEW.status,NEW.transition_actor,NEW.transition_reason,NEW.version,NEW.updated_at);
  INSERT INTO inventory_movements
    SELECT 'release:'||i.id,i.variant_id,i.id,'release',i.quantity,NEW.transition_actor,NEW.status,'release:'||i.id,NEW.updated_at
    FROM order_items i WHERE i.order_id=NEW.id AND NEW.status IN ('rejected','cancelled','expired');
  UPDATE product_variants SET available_stock=available_stock+
    (SELECT quantity FROM order_items WHERE order_id=NEW.id AND variant_id=product_variants.id),version=version+1
    WHERE NEW.status IN ('rejected','cancelled','expired') AND id IN (SELECT variant_id FROM order_items WHERE order_id=NEW.id);
  UPDATE payments SET status=CASE NEW.status WHEN 'completed' THEN 'paid' ELSE 'void' END,
    paid_at=CASE NEW.status WHEN 'completed' THEN NEW.updated_at END
    WHERE order_id=NEW.id AND NEW.status IN ('completed','rejected','cancelled','expired');
  INSERT INTO notifications(id,village_id,user_id,event_key,kind,resource_id,created_at)
    VALUES (NEW.id||':buyer:'||NEW.version,NEW.village_id,NEW.buyer_id,NEW.id||':buyer:'||NEW.version,'order_'||NEW.status,NEW.id,NEW.updated_at);
  INSERT INTO notifications(id,village_id,user_id,event_key,kind,resource_id,created_at)
    SELECT NEW.id||':store:'||NEW.version,NEW.village_id,owner_id,NEW.id||':store:'||NEW.version,'order_seller_'||NEW.status,NEW.id,NEW.updated_at
    FROM stores WHERE id=NEW.store_id AND owner_id IS NOT NEW.transition_actor;
END;
