use crate::{auth::User, http::*};
use pasar_application::valid_phone;
use serde_json::{Value, json};
use std::collections::HashSet;
use worker::*;

pub async fn own_store(db: &D1Database, village: &str, user: &User) -> ApiResult<Option<Value>> {
    one(db,"SELECT id,slug,name,description,origin_area_id,public_contact,public_location,pickup,pickup_instructions,status,reason,version,created_at,updated_at
        FROM stores WHERE village_id=? AND owner_id=?",json!([village,user.id])).await
}

pub async fn store_profile(db: &D1Database, village: &str, user: &User) -> ApiResult<Response> {
    let Some(mut value) = own_store(db, village, user).await? else {
        return json_ok(Value::Null);
    };
    value["areas"] = json!(rows(db,"SELECT d.area_id,d.via_center,d.fee_idr,d.road_m,d.travel_min,d.per_km_idr,d.per_min_idr,a.name,a.active FROM store_delivery d JOIN areas a ON a.id=d.area_id
        WHERE d.store_id=? AND d.active=1 ORDER BY a.name",json!([value["id"]])).await?);
    json_ok(with_iso(value, &["created_at", "updated_at"]))
}

pub async fn owned(db: &D1Database, village: &str, user: &User, active: bool) -> ApiResult<Value> {
    let store = own_store(db, village, user).await?.ok_or(FORBIDDEN)?;
    if store["status"] != "active" && (active || store["status"] != "suspended") {
        return Err(FORBIDDEN);
    }
    Ok(store)
}

fn guard(db: &D1Database, id: &str) -> ApiResult<D1PreparedStatement> {
    stmt(
        db,
        "INSERT INTO write_guards SELECT ?,changes()",
        json!([id]),
    )
}

fn unguard(db: &D1Database, id: &str) -> ApiResult<D1PreparedStatement> {
    stmt(db, "DELETE FROM write_guards WHERE id=?", json!([id]))
}

pub async fn batch(db: &D1Database, statements: Vec<D1PreparedStatement>) -> ApiResult<()> {
    db.batch(statements).await.map_err(|error| {
        let message = error.to_string();
        if message.contains("CHECK constraint failed") || message.contains("STOCK_CONFLICT") {
            STALE
        } else if message.contains("UNIQUE constraint failed")
            || message.contains("FOREIGN KEY constraint failed")
        {
            ApiError::new(
                409,
                "DATA_CONFLICT",
                "Data yang dipilih sudah digunakan atau tidak tersedia.",
            )
        } else {
            SERVICE
        }
    })?;
    Ok(())
}

pub async fn save_store(
    req: &mut Request,
    db: &D1Database,
    village: &str,
    user: &User,
    applying: bool,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let name = text(&data, "name", 3, 100)?;
    let description = text(&data, "description", 10, 1500)?;
    let location = text(&data, "public_location", 3, 160)?;
    let contact = data["public_contact"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let pickup = data["pickup"].as_bool().ok_or(INVALID)?;
    let instructions = if pickup {
        Some(text(&data, "pickup_instructions", 3, 300)?)
    } else {
        None
    };
    if contact.is_some_and(|phone| !valid_phone(phone)) {
        return Err(INVALID);
    }
    let area_entries = data["areas"].as_array().ok_or(INVALID)?;
    if area_entries.len() > 100 || (!pickup && area_entries.is_empty()) {
        return Err(INVALID);
    }
    let mut areas = HashSet::new();
    for entry in area_entries {
        let area = require_id(text(entry, "area_id", 1, 80)?)?;
        integer(entry, "fee_idr", 0, pasar_domain::MAX_PRICE)?;
        if !entry["road_m"].is_null() {
            integer(entry, "road_m", 100, 100000)?;
            integer(entry, "travel_min", 1, 360)?;
            integer(entry, "per_km_idr", 0, 100000)?;
            integer(entry, "per_min_idr", 0, 10000)?;
        } else if ["travel_min", "per_km_idr", "per_min_idr"]
            .iter()
            .any(|key| !entry[key].is_null())
        {
            return Err(INVALID);
        }
        if let Some(flag) = entry.get("via_center") {
            let via_center = flag.as_bool().ok_or(INVALID)?;
            if via_center && entry["road_m"].is_null() {
                return Err(INVALID);
            }
        }
        if !areas.insert(area) {
            return Err(INVALID);
        }
    }
    let active_areas = rows(
        db,
        "SELECT id FROM areas WHERE village_id=? AND active=1",
        json!([village]),
    )
    .await?;
    if areas
        .iter()
        .any(|id| !active_areas.iter().any(|area| area["id"] == **id))
    {
        return Err(INVALID);
    }
    let current = own_store(db, village, user).await?;
    let origin = data
        .get("origin_area_id")
        .or_else(|| {
            current
                .as_ref()
                .and_then(|store| store.get("origin_area_id"))
        })
        .unwrap_or(&Value::Null);
    if !origin.is_null() {
        let origin_id = require_id(origin.as_str().ok_or(INVALID)?)?;
        let valid_origin = one(
            db,
            "SELECT a.id FROM areas a JOIN areas parent ON a.parent_area_id=parent.id
             WHERE a.village_id=? AND a.id=? AND a.active=1 AND parent.bps_code='3326020013'",
            json!([village, origin_id]),
        )
        .await?;
        if valid_origin.is_none() {
            return Err(INVALID);
        }
    }
    let command = id()?;
    let new_id;
    let store_id = match &current {
        Some(store) => store["id"].as_str().ok_or(SERVICE)?,
        None => {
            new_id = id()?;
            &new_id
        }
    };
    let time = now();
    let change = match &current {
        None if applying => {
            let slug = format!(
                "{}-{}",
                {
                    let base = slug(name);
                    if base.is_empty() {
                        "toko".to_owned()
                    } else {
                        base
                    }
                },
                &store_id[..8]
            );
            stmt(db,"INSERT INTO stores(id,village_id,owner_id,slug,name,description,public_contact,public_location,pickup,pickup_instructions,status,updated_at,created_at,origin_area_id)
              VALUES (?,?,?,?,?,?,?,?,?,?,'pending',?,?,?)",json!([store_id,village,user.id,slug,name,description,contact,location,pickup,instructions,time,time,origin]))?
        }
        Some(store) => {
            let status = if applying { "rejected" } else { "active" };
            if store["status"] != status {
                return Err(STALE);
            }
            let next = if applying { "pending" } else { "active" };
            let version = integer(&data, "version", 1, i32::MAX.into())?;
            stmt(db,"UPDATE stores SET name=?1,description=?2,public_contact=?3,public_location=?4,pickup=?5,pickup_instructions=?6,
                status=?7,reason=NULL,updated_at=?8,version=version+1,origin_area_id=?14
                WHERE id=?9 AND village_id=?10 AND owner_id=?11 AND status=?12 AND version=?13",
                json!([name,description,contact,location,pickup,instructions,next,time,store_id,village,user.id,status,version,origin]))?
        }
        None => return Err(FORBIDDEN),
    };
    let mut statements = vec![
        change,
        guard(db, &command)?,
        stmt(
            db,
            "DELETE FROM store_delivery WHERE store_id=?",
            json!([store_id]),
        )?,
    ];
    let area_guard = id()?;
    statements.push(stmt(
        db,
        "INSERT INTO store_delivery(village_id,store_id,area_id,fee_idr,road_m,travel_min,per_km_idr,per_min_idr,via_center)
        SELECT ?1,?2,a.id,j.value->>'fee_idr',j.value->>'road_m',j.value->>'travel_min',
            coalesce(j.value->>'per_km_idr',0),coalesce(j.value->>'per_min_idr',0),
            coalesce(j.value->>'via_center',0)
        FROM json_each(?3) j JOIN areas a ON a.id=j.value->>'area_id'
        LEFT JOIN lambanggelun_routes r ON r.origin_id=?4 AND r.destination_id=a.id
        WHERE a.village_id=?1 AND a.active=1
          AND (coalesce(j.value->>'via_center',0)=0
               OR (r.road_m=j.value->>'road_m' AND r.travel_min=j.value->>'travel_min'))",
        json!([village, store_id, data["areas"].to_string(), origin]),
    )?);
    statements.push(stmt(
        db,
        "INSERT INTO write_guards SELECT ?, CASE WHEN changes()=? THEN 1 ELSE 0 END",
        json!([area_guard, area_entries.len()]),
    )?);
    statements.push(unguard(db, &area_guard)?);
    statements.push(unguard(db, &command)?);
    batch(db, statements).await?;
    store_profile(db, village, user).await
}

pub async fn products(req: &Request, db: &D1Database, store: &Value) -> ApiResult<Response> {
    let (key, id, limit) = cursor(req, 9_000_000_000_000_000)?;
    let filter = req
        .url()?
        .query_pairs()
        .find(|(name, _)| name == "status")
        .map(|(_, value)| value.into_owned());
    if filter
        .as_deref()
        .is_some_and(|status| !matches!(status, "draft" | "published" | "archived" | "blocked"))
    {
        return Err(INVALID);
    }
    let result = rows(db,"SELECT p.id,p.slug,p.name,p.status,p.reason,p.version,p.created_at sort_key,
      (SELECT min(price_idr) FROM product_variants WHERE product_id=p.id AND active=1) price_idr,
      (SELECT COALESCE(sum(available_stock),0) FROM product_variants WHERE product_id=p.id AND active=1) stock
      FROM products p WHERE p.store_id=?1 AND (p.created_at,p.id)<(?2,?3) AND (?4 IS NULL OR p.status=?4)
      ORDER BY p.created_at DESC,p.id DESC LIMIT ?5",json!([store["id"],key,id,filter,limit+1])).await?;
    list(result, limit)
}

pub async fn product(db: &D1Database, store: &Value, product_id: &str) -> ApiResult<Response> {
    let mut value = one(db,"SELECT id,name,slug,description,category_id,status,reason,version FROM products WHERE id=? AND store_id=?",json!([product_id,store["id"]])).await?.ok_or(MISSING)?;
    value["variants"] = json!(rows(db,"SELECT id,label,price_idr,available_stock stock,version,active FROM product_variants WHERE product_id=? ORDER BY active DESC,label,id",json!([product_id])).await?);
    value["images"] = json!(rows(db,"SELECT i.media_id,i.alt_text FROM product_images i WHERE i.product_id=? ORDER BY i.position",json!([product_id])).await?);
    value["movements"] = json!(
        rows(
            db,
            "SELECT m.kind,m.delta,m.reason,m.created_at,v.label
      FROM inventory_movements m JOIN product_variants v ON v.id=m.variant_id WHERE v.product_id=?
      ORDER BY m.created_at DESC,m.id DESC LIMIT 30",
            json!([product_id])
        )
        .await?
        .into_iter()
        .map(|row| with_iso(row, &["created_at"]))
        .collect::<Vec<_>>()
    );
    json_ok(value)
}

pub async fn save_product(
    req: &mut Request,
    db: &D1Database,
    store: &Value,
    village: &str,
    user: &User,
    product_id: Option<&str>,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let name = text(&data, "name", 2, 120)?;
    let description = text(&data, "description", 3, 3000)?;
    let category = require_id(text(&data, "category_id", 1, 80)?)?;
    let variants = data["variants"]
        .as_array()
        .filter(|list| (1..=20).contains(&list.len()))
        .ok_or(INVALID)?;
    let images = data["images"]
        .as_array()
        .filter(|list| list.len() <= 5)
        .ok_or(INVALID)?;
    let mut labels = HashSet::new();
    let mut ids = HashSet::new();
    for variant in variants {
        let label = text(variant, "label", 1, 80)?;
        if !labels.insert(label.to_lowercase()) {
            return Err(INVALID);
        }
        integer(variant, "price_idr", 1, pasar_domain::MAX_PRICE)?;
        if let Some(id) = variant["id"].as_str() {
            require_id(id)?;
            if product_id.is_none() || !ids.insert(id) {
                return Err(INVALID);
            }
        } else {
            integer(variant, "stock", 0, 1000000)?;
        }
    }
    let mut media_ids = HashSet::new();
    for image in images {
        let media_id = require_id(text(image, "media_id", 1, 80)?)?;
        text(image, "alt_text", 1, 180)?;
        if !media_ids.insert(media_id) {
            return Err(INVALID);
        }
    }
    let store_id = store["id"].as_str().ok_or(SERVICE)?;
    if one(
        db,
        "SELECT id FROM categories WHERE village_id=? AND id=? AND active=1",
        json!([village, category]),
    )
    .await?
    .is_none()
    {
        return Err(INVALID);
    }
    let owned_media = rows(db,"SELECT id FROM media_objects WHERE store_id=? AND state IN ('staging','published') AND id IN (SELECT value FROM json_each(?))",
        json!([store_id,json!(media_ids).to_string()])).await?;
    if owned_media.len() != media_ids.len() {
        return Err(INVALID);
    }
    let time = now();
    let command = id()?;
    let new_id;
    let update;
    let product_id = if let Some(product_id) = product_id {
        let version = integer(&data, "version", 1, i32::MAX.into())?;
        if one(
            db,
            "SELECT id FROM products WHERE store_id=? AND id=?",
            json!([store_id, product_id]),
        )
        .await?
        .is_none()
        {
            return Err(MISSING);
        }
        let owned_variants = rows(db,"SELECT id FROM product_variants WHERE product_id=? AND id IN (SELECT value FROM json_each(?))",
            json!([product_id,json!(ids).to_string()])).await?;
        if owned_variants.len() != ids.len() {
            return Err(INVALID);
        }
        update = stmt(db,"UPDATE products SET name=?1,description=?2,category_id=?3,updated_at=?4,version=version+1
          WHERE id=?5 AND store_id=?6 AND version=?7 AND status<>'blocked'
          AND EXISTS(SELECT 1 FROM stores WHERE id=?6 AND status='active')
          AND EXISTS(SELECT 1 FROM categories WHERE id=?3 AND village_id=?8 AND active=1)",
          json!([name,description,category,time,product_id,store_id,version,village]))?;
        product_id
    } else {
        new_id = id()?;
        let product_slug = format!(
            "{}-{}",
            {
                let base = slug(name);
                if base.is_empty() {
                    "produk".to_owned()
                } else {
                    base
                }
            },
            &new_id[..8]
        );
        update = stmt(db,"INSERT INTO products(id,village_id,store_id,category_id,slug,name,description,created_at,updated_at)
          SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?8 WHERE EXISTS(SELECT 1 FROM stores WHERE id=?3 AND status='active')
          AND EXISTS(SELECT 1 FROM categories WHERE id=?4 AND village_id=?2 AND active=1)",
          json!([new_id,village,store_id,category,product_slug,name,description,time]))?;
        &new_id
    };
    let mut statements = vec![
        update,
        guard(db, &command)?,
        stmt(
            db,
            "UPDATE product_variants SET active=0,version=version+1 WHERE product_id=? AND active=1",
            json!([product_id]),
        )?,
        stmt(
            db,
            "DELETE FROM product_images WHERE product_id=?",
            json!([product_id]),
        )?,
    ];
    for variant in variants {
        if let Some(variant_id) = variant["id"].as_str() {
            statements.push(stmt(db,"UPDATE product_variants SET label=?,price_idr=?,active=1,version=version+1 WHERE id=? AND product_id=?",
                json!([variant["label"].as_str().map(str::trim),variant["price_idr"],variant_id,product_id]))?);
        } else {
            let variant_id = id()?;
            let stock = variant["stock"].as_i64().ok_or(INVALID)?;
            statements.push(stmt(
                db,
                "INSERT INTO product_variants(id,product_id,label,price_idr,available_stock)
              VALUES (?,?,?,?,0)",
                json!([
                    variant_id,
                    product_id,
                    variant["label"].as_str().map(str::trim),
                    variant["price_idr"]
                ]),
            )?);
            if stock > 0 {
                statements.push(stmt(db,"INSERT INTO inventory_movements VALUES (?,?,NULL,'adjust',?,?,'Stok awal',?,?)",
                    json!([id()?,variant_id,stock,user.id,format!("initial:{variant_id}"),time]))?);
            }
        }
    }
    for (position, image) in images.iter().enumerate() {
        statements.push(stmt(
            db,
            "INSERT INTO product_images VALUES (?,?,?,?,?)",
            json!([
                product_id,
                image["media_id"],
                store_id,
                position,
                image["alt_text"].as_str().map(str::trim)
            ]),
        )?);
    }
    // Updating the photo selection sends a published product back to draft until its new media has passed publication.
    statements.push(stmt(db,"UPDATE products SET status='draft' WHERE id=? AND status='published'
      AND (NOT EXISTS(SELECT 1 FROM product_images WHERE product_id=products.id)
        OR EXISTS(SELECT 1 FROM product_images i JOIN media_objects m ON m.id=i.media_id WHERE i.product_id=products.id AND m.state<>'published'))",json!([product_id]))?);
    statements.push(unguard(db, &command)?);
    batch(db, statements).await?;
    product(db, store, product_id).await
}

pub async fn set_product_state(
    req: &mut Request,
    env: &Env,
    db: &D1Database,
    store: &Value,
    product: &str,
    action: &str,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let version = integer(&data, "version", 1, i32::MAX.into())?;
    if one(
        db,
        "SELECT id FROM products WHERE store_id=? AND id=?",
        json!([store["id"], product]),
    )
    .await?
    .is_none()
    {
        return Err(MISSING);
    }
    let command = id()?;
    let time = now();
    let mut statements = Vec::new();
    if action == "publish" {
        let images = rows(db,"SELECT m.id,m.object_key,m.state FROM product_images i JOIN media_objects m ON m.id=i.media_id
          WHERE i.product_id=? AND i.store_id=? ORDER BY i.position",json!([product,store["id"]])).await?;
        if images.is_empty() {
            return Err(ApiError::new(
                422,
                "PHOTO_REQUIRED",
                "Unggah minimal satu foto sebelum menerbitkan produk.",
            ));
        }
        for image in images {
            let key = image["object_key"].as_str().ok_or(SERVICE)?;
            if image["state"] == "staging" {
                crate::media::promote(env, key).await?;
                statements.push(stmt(db,"UPDATE media_objects SET state='published',expires_at=NULL WHERE id=? AND state='staging'",json!([image["id"]]))?);
            }
        }
        statements.push(stmt(db,"UPDATE products SET status='published',version=version+1,updated_at=?1
          WHERE id=?2 AND store_id=?3 AND version=?4 AND status IN ('draft','archived','published')
          AND EXISTS(SELECT 1 FROM stores WHERE id=?3 AND status='active')
          AND EXISTS(SELECT 1 FROM categories c WHERE c.id=products.category_id AND c.active=1)
          AND EXISTS(SELECT 1 FROM product_variants WHERE product_id=?2 AND active=1)
          AND EXISTS(SELECT 1 FROM product_images WHERE product_id=?2)
          AND NOT EXISTS(SELECT 1 FROM product_images i JOIN media_objects m ON m.id=i.media_id WHERE i.product_id=?2 AND m.state<>'published')",
          json!([time,product,store["id"],version]))?);
    } else {
        statements.push(stmt(
            db,
            "UPDATE products SET status='archived',version=version+1,updated_at=?
          WHERE id=? AND store_id=? AND version=? AND status IN ('draft','published')",
            json!([time, product, store["id"], version]),
        )?);
    }
    statements.push(guard(db, &command)?);
    statements.push(unguard(db, &command)?);
    batch(db, statements).await?;
    self::product(db, store, product).await
}

pub async fn adjust(
    req: &mut Request,
    db: &D1Database,
    store: &Value,
    user: &User,
    variant: &str,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let version = integer(&data, "version", 1, i32::MAX.into())?;
    let delta = integer(&data, "delta", -1000000, 1000000)?;
    if delta == 0 {
        return Err(INVALID);
    }
    let reason = text(&data, "reason", 3, 250)?;
    let key = require_id(text(&data, "idempotency_key", 16, 80)?)?;
    let key = format!("adjust:{}:{key}", user.id);
    let current = one(db,"SELECT v.id,v.available_stock stock,v.version FROM product_variants v JOIN products p ON p.id=v.product_id
        WHERE v.id=? AND p.store_id=?",json!([variant,store["id"]])).await?.ok_or(MISSING)?;
    if let Some(prior) = one(
        db,
        "SELECT variant_id,delta,reason FROM inventory_movements WHERE request_key=?",
        json!([key]),
    )
    .await?
    {
        if prior["variant_id"] != variant || prior["delta"] != delta || prior["reason"] != reason {
            return Err(STALE);
        }
        return json_ok(current);
    }
    let command = id()?;
    batch(db,vec![
        stmt(db,"INSERT INTO inventory_movements(id,variant_id,kind,delta,actor_id,reason,request_key,created_at)
          SELECT ?1,v.id,'adjust',?2,?3,?4,?5,?6 FROM product_variants v JOIN products p ON p.id=v.product_id JOIN stores s ON s.id=p.store_id
          WHERE v.id=?7 AND v.version=?8 AND p.store_id=?9 AND s.status='active' AND v.active=1 AND p.status<>'blocked'",
          json!([id()?,delta,user.id,reason,key,now(),variant,version,store["id"]]))?,
        guard(db,&command)?,unguard(db,&command)?,
    ]).await?;
    json_ok(
        one(
            db,
            "SELECT id,available_stock stock,version FROM product_variants WHERE id=?",
            json!([variant]),
        )
        .await?
        .ok_or(MISSING)?,
    )
}

pub async fn summary(req: &Request, db: &D1Database, store: &Value) -> ApiResult<Response> {
    let period = req
        .url()?
        .query_pairs()
        .find(|(key, _)| key == "period")
        .map(|(_, value)| value.into_owned());
    let days = match period.as_deref() {
        Some("day") => 1,
        Some("week") => 7,
        None | Some("month") => 30,
        _ => return Err(INVALID),
    };
    let start =
        ((now() + 25_200_000).div_euclid(86_400_000) - (days - 1)) * 86_400_000 - 25_200_000;
    let sales = one(db,"SELECT
      (SELECT count(*) FROM orders WHERE store_id=?1 AND status='pending') pending,
      (SELECT count(*) FROM orders WHERE store_id=?1 AND status IN ('accepted','preparing','ready_for_pickup','out_for_delivery')) processing,
      (SELECT count(*) FROM products WHERE store_id=?1 AND status='published') products,
      (SELECT count(*) FROM product_variants v JOIN products p ON p.id=v.product_id
       WHERE p.store_id=?1 AND p.status='published' AND v.active=1 AND v.available_stock<=3) low_stock,
      (SELECT count(*) FROM orders o JOIN payments p ON p.order_id=o.id WHERE o.store_id=?1 AND p.status='paid' AND p.paid_at>=?2) completed,
      (SELECT coalesce(sum(p.amount_idr),0) FROM orders o JOIN payments p ON p.order_id=o.id WHERE o.store_id=?1 AND p.status='paid' AND p.paid_at>=?2) sales_idr",
      json!([store["id"],start])).await?.ok_or(SERVICE)?;
    json_ok(sales)
}
