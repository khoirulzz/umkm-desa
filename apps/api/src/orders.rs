use crate::{
    auth::{User, hash},
    http::*,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use pasar_application::{normalize_quote, valid_phone};
use pasar_contracts::{CreateOrder, QuoteRequest, Transition};
use pasar_domain::{Actor, OrderState, order_total};
use serde_json::{Value, json};
use sha2::Sha256;
use worker::*;

const STOCK: ApiError = ApiError::new(
    409,
    "STOCK_CHANGED",
    "Stok tidak cukup untuk jumlah yang dipilih.",
);
const PRICE: ApiError = ApiError::new(
    409,
    "PRICE_CHANGED",
    "Harga, layanan, atau masa berlaku ringkasan berubah. Tinjau kembali.",
);
const UNAVAILABLE: ApiError = ApiError::new(
    409,
    "UNAVAILABLE",
    "Toko atau metode penerimaan sedang tidak tersedia.",
);
const IDEMPOTENCY: ApiError = ApiError::new(
    409,
    "IDEMPOTENCY_CONFLICT",
    "Permintaan ini sudah dipakai untuk pesanan lain.",
);

fn quote_mac(env: &Env, buyer: &str, expires: i64, quote: &Value) -> ApiResult<Hmac<Sha256>> {
    let key = env
        .secret("QUOTE_SIGNING_KEY")
        .map_err(|_| SERVICE)?
        .to_string();
    if key.len() < 32 {
        return Err(SERVICE);
    }
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).map_err(|_| SERVICE)?;
    mac.update(json!([buyer, expires, quote]).to_string().as_bytes());
    Ok(mac)
}

fn quote_response(env: &Env, buyer: &str, mut quote: Value) -> ApiResult<Value> {
    let expires = now() + 300_000;
    let signature = quote_mac(env, buyer, expires, &quote)?
        .finalize()
        .into_bytes();
    quote["quote_fingerprint"] = json!(format!("{expires}.{}", URL_SAFE_NO_PAD.encode(signature)));
    quote["expires_at"] = json!(iso(expires));
    Ok(quote)
}

async fn quote_data(db: &D1Database, village: &str, input: &QuoteRequest) -> ApiResult<Value> {
    let service = one(
        db,
        "SELECT s.id,s.name,s.pickup_instructions,d.fee_idr,d.road_m,d.travel_min,d.per_km_idr,d.per_min_idr,a.name area_name
        FROM stores s LEFT JOIN store_delivery d ON d.store_id=s.id AND d.area_id=?3 AND d.active=1
        LEFT JOIN areas a ON a.id=d.area_id AND a.active=1
        WHERE s.village_id=?1 AND s.id=?2 AND s.status='active'
        AND ((?3 IS NULL AND s.pickup=1) OR (?3 IS NOT NULL AND a.id IS NOT NULL))",
        json!([village, input.store_id, input.area_id]),
    )
    .await?
    .ok_or(UNAVAILABLE)?;
    let requested_ids = input
        .items
        .iter()
        .map(|line| &line.variant_id)
        .collect::<Vec<_>>();
    let mut found = rows(
        db,
        "SELECT v.id,v.label,v.price_idr,v.available_stock,p.name
        FROM product_variants v JOIN products p ON p.id=v.product_id
        WHERE p.village_id=?1 AND p.store_id=?2 AND p.status='published' AND v.active=1
        AND v.id IN (SELECT value FROM json_each(?3)) ORDER BY v.id",
        json!([village, input.store_id, json!(requested_ids).to_string()]),
    )
    .await?;
    if found.len() != input.items.len() {
        return Err(STOCK);
    }
    let mut items = Vec::new();
    let mut prices = Vec::new();
    for (variant, line) in found.iter_mut().zip(&input.items) {
        if variant["id"] != line.variant_id
            || variant["available_stock"].as_i64().unwrap_or(0) < line.quantity
        {
            return Err(STOCK);
        }
        let unit = variant["price_idr"].as_i64().ok_or(SERVICE)?;
        items.push(
            json!({"variant_id":line.variant_id,"quantity":line.quantity,
            "product_name":variant["name"],"variant_label":variant["label"],"unit_price_idr":unit,
            "line_total_idr":unit.checked_mul(line.quantity).ok_or(INVALID)?}),
        );
        prices.push((unit, line.quantity));
    }
    let fee = crate::seller::delivery_fee(&service);
    let (subtotal, total) = order_total(prices, fee).ok_or(INVALID)?;
    Ok(
        json!({"items":items,"store_id":input.store_id,"store_name":service["name"],
        "fulfillment":input.fulfillment,"area_id":input.area_id,"area_name":service["area_name"],
        "pickup_instructions":if input.fulfillment=="pickup" { service["pickup_instructions"].clone() } else { Value::Null },
        "subtotal_idr":subtotal,"delivery_fee_idr":fee,"total_idr":total}),
    )
}

pub async fn quote(
    req: &mut Request,
    env: &Env,
    db: &D1Database,
    village: &str,
    user: &User,
) -> ApiResult<Response> {
    let mut input: QuoteRequest = body(req).await?;
    if !normalize_quote(&mut input) {
        return Err(INVALID);
    }
    json_ok(quote_response(
        env,
        &user.id,
        quote_data(db, village, &input).await?,
    )?)
}

async fn replay(
    db: &D1Database,
    actor: &str,
    key: &str,
    fingerprint: &str,
) -> ApiResult<Option<String>> {
    let value = one(db,"SELECT request_hash,resource_id FROM idempotency_keys WHERE actor_id=? AND scope='checkout' AND key=?",
        json!([actor,key])).await?;
    match value {
        Some(value) if value["request_hash"] == fingerprint => {
            Ok(Some(string(&value, "resource_id")))
        }
        Some(_) => Err(IDEMPOTENCY),
        None => Ok(None),
    }
}

pub async fn create(
    req: &mut Request,
    env: &Env,
    db: &D1Database,
    village: &str,
    user: &User,
    request_id: &str,
) -> ApiResult<Response> {
    let key = req
        .headers()
        .get("Idempotency-Key")?
        .filter(|key| (16..=80).contains(&key.len()))
        .ok_or(BAD)?;
    require_id(&key)?;
    let mut payload: CreateOrder = body(req).await?;
    let mut input = QuoteRequest {
        store_id: payload.store_id.clone(),
        items: payload.items.clone(),
        fulfillment: payload.fulfillment.clone(),
        area_id: payload.area_id.clone(),
    };
    if !normalize_quote(&mut input) {
        return Err(INVALID);
    }
    payload.items = input.items.clone();
    let recipient = &mut payload.recipient;
    recipient.name = recipient.name.trim().to_owned();
    recipient.phone = recipient.phone.trim().to_owned();
    recipient.address = recipient
        .address
        .as_deref()
        .map(str::trim)
        .map(str::to_owned);
    if input.fulfillment == "pickup" {
        recipient.address = None;
        recipient.pin = None;
    }
    if !(2..=100).contains(&recipient.name.chars().count())
        || recipient.name.chars().any(char::is_control)
        || !valid_phone(&recipient.phone)
        || (input.fulfillment == "delivery"
            && recipient.address.as_ref().is_none_or(|address| {
                !(5..=400).contains(&address.chars().count())
                    || address.chars().any(|c| c.is_control() && c != '\n')
            }))
    {
        return Err(INVALID);
    }
    if recipient.pin.as_ref().is_some_and(|pin| {
        !(-90.0..=90.0).contains(&pin.latitude) || !(-180.0..=180.0).contains(&pin.longitude)
    }) {
        return Err(INVALID);
    }
    let fingerprint =
        hash(serde_json::to_vec(&json!([input, payload.recipient])).map_err(|_| INVALID)?);
    if let Some(order) = replay(db, &user.id, &key, &fingerprint).await? {
        return detail(db, village, user, Actor::Buyer, &order).await;
    }
    let quote = quote_data(db, village, &input).await?;
    let valid = if let Some((expires, signature)) = payload.quote_fingerprint.split_once('.') {
        match (expires.parse::<i64>(), URL_SAFE_NO_PAD.decode(signature)) {
            (Ok(expires), Ok(signature)) if expires > now() && expires <= now() + 300_000 => {
                quote_mac(env, &user.id, expires, &quote)?
                    .verify_slice(&signature)
                    .is_ok()
            }
            _ => false,
        }
    } else {
        false
    };
    if !valid {
        return Err(ApiError {
            fields: Some(json!({"quote":quote_response(env,&user.id,quote)?})),
            ..PRICE
        });
    }
    let recipient = &payload.recipient;
    let order_id = id()?;
    let number = format!("PD-{}", order_id.replace('-', "").to_ascii_uppercase());
    let time = now();
    let minutes = setting(env, "CONFIRM_MINUTES")
        .and_then(|value| value.parse::<i64>().ok())
        .filter(|value| (5..=10080).contains(value))
        .unwrap_or(1440);
    let items = quote["items"].as_array().ok_or(SERVICE)?;
    let mut statements = vec![
        stmt(db,"INSERT INTO idempotency_keys VALUES (?,'checkout',?,?,?,?)",json!([user.id,key,fingerprint,order_id,time+604_800_000]))?,
        stmt(db,"INSERT INTO orders(id,village_id,store_id,buyer_id,order_number,status,fulfillment,
          subtotal_idr,delivery_fee_idr,total_idr,expected_items,recipient_name,recipient_phone,address_snapshot,area_id,area_name_snapshot,
          store_name_snapshot,pickup_instructions_snapshot,confirm_by,transition_request_id,updated_at,created_at,delivery_latitude,delivery_longitude)
          VALUES (?,?,?,?,?,'pending',?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
          json!([order_id,village,input.store_id,user.id,number,input.fulfillment,quote["subtotal_idr"],quote["delivery_fee_idr"],
            quote["total_idr"],items.len(),recipient.name,recipient.phone,recipient.address,input.area_id,quote["area_name"],
            quote["store_name"],quote["pickup_instructions"],time+minutes*60000,request_id,time,time,recipient.pin.as_ref().map(|p| p.latitude),recipient.pin.as_ref().map(|p| p.longitude)]))?,
    ];
    for item in items {
        statements.push(stmt(
            db,
            "INSERT INTO order_items VALUES (?,?,?,?,?,?,?,?)",
            json!([
                id()?,
                order_id,
                item["variant_id"],
                item["product_name"],
                item["variant_label"],
                item["unit_price_idr"],
                item["quantity"],
                item["line_total_idr"]
            ]),
        )?);
    }
    let payment = if input.fulfillment == "pickup" {
        "cash_on_pickup"
    } else {
        "cash_on_delivery"
    };
    statements.push(stmt(
        db,
        "INSERT INTO payments(order_id,method,amount_idr,status) VALUES (?,?,?,'unpaid')",
        json!([order_id, payment, quote["total_idr"]]),
    )?);
    match db.batch(statements).await {
        Ok(_) => Ok(detail(db, village, user, Actor::Buyer, &order_id)
            .await?
            .with_status(201)),
        Err(error) => {
            if let Some(found) = replay(db, &user.id, &key, &fingerprint).await? {
                return detail(db, village, user, Actor::Buyer, &found).await;
            }
            let message = error.to_string();
            if message.contains("STOCK_OR_PRICE_CONFLICT") {
                Err(STOCK)
            } else if message.contains("FULFILLMENT_CONFLICT") {
                Err(PRICE)
            } else {
                Err(SERVICE)
            }
        }
    }
}

fn scope(actor: Actor) -> &'static str {
    match actor {
        Actor::Buyer => "o.buyer_id=?2",
        Actor::Seller => "s.owner_id=?2",
        Actor::Admin => {
            "EXISTS(SELECT 1 FROM village_roles r WHERE r.village_id=o.village_id AND r.user_id=?2 AND r.role='admin')"
        }
        Actor::System => "1=0",
    }
}

fn order_dates(row: Value) -> Value {
    with_iso(row, &["created_at", "updated_at", "confirm_by", "paid_at"])
}

// Use the first purchased line for both the history and the inbox.
pub(crate) const SUMMARY: &str = "
    (SELECT oi.product_name_snapshot FROM order_items oi WHERE oi.order_id=o.id ORDER BY oi.id LIMIT 1) product_name,
    (SELECT m.object_key FROM product_variants v
       JOIN products pr ON pr.id=v.product_id AND pr.status='published' AND pr.store_id=o.store_id
       JOIN stores st ON st.id=pr.store_id AND st.status='active'
       JOIN product_images pi ON pi.product_id=pr.id
       JOIN media_objects m ON m.id=pi.media_id AND m.state='published'
       WHERE v.id=(SELECT oi.variant_id FROM order_items oi WHERE oi.order_id=o.id ORDER BY oi.id LIMIT 1)
       ORDER BY pi.position LIMIT 1) image_key";

pub(crate) fn thumbnail(env: &Env, mut row: Value) -> Value {
    if let Some(fields) = row.as_object_mut() {
        let image = fields
            .remove("image_key")
            .and_then(|key| crate::catalog::media_url(env, key.as_str()?));
        fields.insert("image".into(), json!(image));
    }
    row
}

pub async fn history(
    req: &Request,
    env: &Env,
    db: &D1Database,
    village: &str,
    user: &User,
    actor: Actor,
) -> ApiResult<Response> {
    let (key, id, limit) = cursor(req, 9_000_000_000_000_000)?;
    let status = req
        .url()?
        .query_pairs()
        .find(|(name, _)| name == "status")
        .map(|(_, value)| value.into_owned());
    let allowed = [
        "pending",
        "accepted",
        "preparing",
        "ready_for_pickup",
        "out_for_delivery",
        "completed",
        "rejected",
        "cancelled",
        "expired",
    ];
    let statuses = match status.as_deref() {
        None | Some("") => Value::Null,
        Some("active") => json!(&allowed[..5]),
        Some("closed") => json!(&allowed[6..]),
        Some(value) if allowed.contains(&value) => json!([value]),
        _ => return Err(INVALID),
    };
    let sql = format!(
        "SELECT o.id,o.order_number,o.status,o.fulfillment,o.store_name_snapshot,o.total_idr,
        o.created_at,o.confirm_by,o.created_at sort_key,p.status payment_status,
        (SELECT count(*) FROM order_items WHERE order_id=o.id) item_count, {SUMMARY}
        FROM orders o JOIN stores s ON s.id=o.store_id JOIN payments p ON p.order_id=o.id
        WHERE o.village_id=?1 AND {} AND (o.created_at,o.id)<(?3,?4)
        AND (?5 IS NULL OR o.status IN (SELECT value FROM json_each(?5)))
        ORDER BY o.created_at DESC,o.id DESC LIMIT ?6",
        scope(actor)
    );
    let status_json = (!statuses.is_null()).then(|| statuses.to_string());
    list(
        rows(
            db,
            &sql,
            json!([village, user.id, key, id, status_json, limit + 1]),
        )
        .await?
        .into_iter()
        .map(|row| order_dates(thumbnail(env, row)))
        .collect(),
        limit,
    )
}

async fn scoped_order(
    db: &D1Database,
    village: &str,
    user: &User,
    actor: Actor,
    id: &str,
) -> ApiResult<Value> {
    let sql = format!(
        "SELECT o.*,p.status payment_status,p.method payment_method,p.paid_at,s.status store_status
        FROM orders o JOIN stores s ON s.id=o.store_id JOIN payments p ON p.order_id=o.id
        WHERE o.village_id=?1 AND {} AND o.id=?3",
        scope(actor)
    );
    one(db, &sql, json!([village, user.id, id]))
        .await?
        .ok_or(MISSING)
}

pub async fn detail(
    db: &D1Database,
    village: &str,
    user: &User,
    actor: Actor,
    id: &str,
) -> ApiResult<Response> {
    let mut value = order_dates(scoped_order(db, village, user, actor, id).await?);
    if let Some(map) = value.as_object_mut() {
        for field in [
            "transition_actor",
            "transition_request_id",
            "buyer_id",
            "village_id",
            "expected_items",
        ] {
            map.remove(field);
        }
    }
    value["items"] = json!(rows(db,"SELECT variant_id,product_name_snapshot,variant_label_snapshot,unit_price_idr,quantity,line_total_idr FROM order_items WHERE order_id=? ORDER BY id",json!([id])).await?);
    value["events"] = json!(rows(db,"SELECT to_status,reason,created_at FROM order_events WHERE order_id=? ORDER BY event_version",json!([id])).await?
        .into_iter().map(|row| with_iso(row,&["created_at"])).collect::<Vec<_>>());
    json_ok(value)
}

const CHANGE: &str = "UPDATE orders SET status=?1,version=version+1,transition_actor=?2,transition_reason=?3,transition_request_id=?4,updated_at=?5
    WHERE id=?6 AND version=?7 AND status=?8 AND (?1<>'accepted' OR confirm_by>CAST(unixepoch('subsec')*1000 AS INTEGER))";

pub async fn transition(
    req: &mut Request,
    db: &D1Database,
    village: &str,
    user: &User,
    actor: Actor,
    order_id: &str,
    request_id: &str,
) -> ApiResult<Response> {
    let input: Transition = body(req).await?;
    let current = scoped_order(db, village, user, actor, order_id).await?;
    if current["version"] != input.version {
        return Err(STALE);
    }
    let action = match actor {
        Actor::Buyer | Actor::Admin => "cancel",
        _ => input.action.as_deref().ok_or(INVALID)?,
    };
    let status = current["status"].as_str().ok_or(SERVICE)?;
    let timestamp = now();
    let state = OrderState {
        status,
        fulfillment: current["fulfillment"].as_str().ok_or(SERVICE)?,
        store_active: current["store_status"] == "active",
        confirm_by: current["confirm_by"].as_i64().ok_or(SERVICE)?,
    };
    let next = state.next(actor, action, timestamp).ok_or(ApiError::new(
        409,
        "INVALID_TRANSITION",
        "Status pesanan sudah berubah atau tindakan ini tidak tersedia.",
    ))?;
    let reason = input
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty());
    if reason
        .is_some_and(|reason| reason.chars().count() > 300 || reason.chars().any(char::is_control))
        || (actor != Actor::Buyer && matches!(action, "cancel" | "reject") && reason.is_none())
        || (action == "complete" && input.confirmed != Some(true))
    {
        return Err(INVALID);
    }
    let update = stmt(
        db,
        CHANGE,
        json!([
            next,
            user.id,
            reason,
            request_id,
            timestamp,
            order_id,
            input.version,
            status
        ]),
    )?;
    let result = if actor == Actor::Admin {
        let guard = id()?;
        db.batch(vec![
            update,
            stmt(
                db,
                "INSERT INTO write_guards SELECT ?,changes()",
                json!([guard]),
            )?,
            audit(
                db,
                village,
                &user.id,
                ("order", order_id),
                "order_cancel",
                request_id,
                reason,
            )?,
            stmt(db, "DELETE FROM write_guards WHERE id=?", json!([guard]))?,
        ])
        .await
        .map(|results| results.into_iter().next())
    } else {
        update.run().await.map(Some)
    };
    match result {
        Ok(Some(value)) if value.meta()?.and_then(|meta| meta.changes).unwrap_or(0) > 0 => {
            detail(db, village, user, actor, order_id).await
        }
        Ok(_) => Err(STALE),
        Err(error)
            if error.to_string().contains("INVALID_TRANSITION")
                || error.to_string().contains("matched=1") =>
        {
            Err(STALE)
        }
        Err(_) => Err(SERVICE),
    }
}

pub async fn expire(db: &D1Database) -> ApiResult<usize> {
    let time = now();
    let pending = rows(
        db,
        "SELECT id,version,confirm_by FROM orders WHERE status='pending' AND confirm_by<=?
      ORDER BY confirm_by,id LIMIT 30",
        json!([time]),
    )
    .await?;
    let request_id = id()?;
    let batch = pending
        .iter()
        .filter(|value| {
            OrderState {
                status: "pending",
                fulfillment: "",
                store_active: false,
                confirm_by: value["confirm_by"].as_i64().unwrap_or_default(),
            }
            .next(Actor::System, "expire", time)
            .is_some()
        })
        .map(|value| {
            stmt(
                db,
                CHANGE,
                json!([
                    "expired",
                    null,
                    null,
                    request_id,
                    time,
                    value["id"],
                    value["version"],
                    "pending"
                ]),
            )
        })
        .collect::<ApiResult<Vec<_>>>()?;
    if batch.is_empty() {
        return Ok(0);
    }
    Ok(db.batch(batch).await?.len())
}

pub async fn recovery(
    req: &Request,
    db: &D1Database,
    village: &str,
    user: &User,
) -> ApiResult<Response> {
    let key = req.headers().get("Idempotency-Key")?.ok_or(BAD)?;
    require_id(&key)?;
    let saved = one(
        db,
        "SELECT resource_id FROM idempotency_keys WHERE actor_id=? AND scope='checkout' AND key=?",
        json!([user.id, key]),
    )
    .await?;
    if let Some(order) = saved {
        detail(
            db,
            village,
            user,
            Actor::Buyer,
            order["resource_id"].as_str().ok_or(SERVICE)?,
        )
        .await
    } else {
        json_ok(Value::Null)
    }
}

pub async fn admin_context(
    db: &D1Database,
    village: &str,
    user: &User,
    id: &str,
) -> ApiResult<Response> {
    let value = scoped_order(db, village, user, Actor::Admin, id).await?;
    json_ok(
        json!({"id":value["id"],"order_number":value["order_number"],"status":value["status"],"version":value["version"]}),
    )
}
