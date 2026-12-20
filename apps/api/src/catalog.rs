use crate::http::*;
use serde_json::{Value, json};
use worker::*;

const PRODUCT: &str = "SELECT p.id,p.slug,p.name,p.description,p.updated_at,p.created_at,p.created_at sort_key,
    c.slug category_slug,c.name category_name,s.id store_id,s.slug store_slug,s.name store_name,
    min(v.price_idr) price_idr,max(v.price_idr) max_price_idr,sum(v.available_stock) stock,count(v.id) variant_count,
    (SELECT m.object_key FROM product_images i JOIN media_objects m ON m.id=i.media_id
     WHERE i.product_id=p.id AND m.state='published' ORDER BY i.position LIMIT 1) image_key,
    (SELECT i.alt_text FROM product_images i JOIN media_objects m ON m.id=i.media_id
     WHERE i.product_id=p.id AND m.state='published' ORDER BY i.position LIMIT 1) image_alt
    FROM products p JOIN stores s ON s.id=p.store_id AND s.status='active'
    JOIN categories c ON c.id=p.category_id JOIN product_variants v ON v.product_id=p.id AND v.active=1
    WHERE p.village_id=?1 AND p.status='published'";

fn query(req: &Request, name: &str) -> ApiResult<Option<String>> {
    let result = req
        .url()?
        .query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if result
        .as_ref()
        .is_some_and(|value| value.chars().count() > 80)
    {
        return Err(INVALID);
    }
    Ok(result)
}

fn prefix(value: Option<String>) -> Option<String> {
    value.map(|value| {
        format!(
            "{}%",
            value
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        )
    })
}

pub fn media_url(env: &Env, key: &str) -> Option<String> {
    if let Some(origin) = setting(env, "MEDIA_BASE_URL") {
        return Some(format!("{}/{key}", origin.trim_end_matches('/')));
    }
    (setting(env, "ENVIRONMENT").as_deref() == Some("local"))
        .then(|| format!("/api/v1/media/{key}"))
}

fn public_product(env: &Env, mut row: Value) -> Value {
    row["image"] = json!(
        row["image_key"]
            .as_str()
            .and_then(|key| media_url(env, key))
    );
    if let Some(object) = row.as_object_mut() {
        object.remove("image_key");
    }
    with_iso(row, &["created_at", "updated_at"])
}

pub async fn products(
    req: &Request,
    env: &Env,
    db: &D1Database,
    village: &str,
    store_slug: Option<&str>,
) -> ApiResult<Response> {
    let sort = query(req, "sort")?;
    let (sort_expr, order, cmp, default) = match sort.as_deref() {
        None | Some("latest" | "discovery") => {
            ("p.created_at", "DESC", "<", 9_000_000_000_000_000_i64)
        }
        Some("price_asc") => ("min(v.price_idr)", "ASC", ">", 0),
        Some("price_desc") => ("min(v.price_idr)", "DESC", "<", 9_000_000_000_000_000_i64),
        _ => return Err(INVALID),
    };
    let (key, cursor, limit) = cursor(req, default)?;
    let category = query(req, "category")?;
    let store = store_slug.map(str::to_owned).or(query(req, "store")?);
    let sql = if sort.as_deref() == Some("discovery") {
        let ranked = include_str!("discovery.sql");
        format!(
            "{ranked} {PRODUCT} AND p.id IN (SELECT id FROM batch) GROUP BY p.id
             ORDER BY (SELECT sold_out FROM batch WHERE id=p.id),
                      (SELECT turn FROM batch WHERE id=p.id), p.created_at DESC, p.id DESC"
        )
    } else {
        format!("{} AND (?2 IS NULL OR (c.slug=?2 AND c.active=1)) AND (?3 IS NULL OR s.slug=?3)
       AND (?4 IS NULL OR p.name LIKE ?4 ESCAPE '\\' OR s.name LIKE ?4 ESCAPE '\\' OR c.name LIKE ?4 ESCAPE '\\')
       GROUP BY p.id HAVING ({sort_expr},p.id) {cmp} (?5,?6)
       ORDER BY {sort_expr} {order},p.id {order} LIMIT ?7",
        PRODUCT.replace("p.created_at sort_key",&format!("{sort_expr} sort_key")))
    };
    let result = rows(
        db,
        &sql,
        json!([
            village,
            category,
            store,
            prefix(query(req, "q")?),
            key,
            cursor,
            limit + 1
        ]),
    )
    .await?;
    list(
        result
            .into_iter()
            .map(|row| public_product(env, row))
            .collect(),
        limit,
    )
}

pub async fn product(env: &Env, db: &D1Database, village: &str, slug: &str) -> ApiResult<Response> {
    let sql = format!("{PRODUCT} AND p.slug=?2 GROUP BY p.id");
    let mut product = public_product(
        env,
        one(db, &sql, json!([village, slug]))
            .await?
            .ok_or(MISSING)?,
    );
    let product_id = string(&product, "id");
    let store_id = string(&product, "store_id");
    product["variants"] = json!(rows(db,"SELECT id,label,price_idr,available_stock stock FROM product_variants WHERE product_id=? AND active=1 ORDER BY label,id",json!([product_id])).await?);
    product["images"] = json!(rows(db,"SELECT m.object_key,i.alt_text FROM product_images i JOIN media_objects m ON m.id=i.media_id
      WHERE i.product_id=? AND m.state='published' ORDER BY i.position",json!([product_id])).await?.into_iter()
        .filter_map(|entry| Some(json!({"url":media_url(env,entry["object_key"].as_str()?)?,"alt":entry["alt_text"]}))).collect::<Vec<_>>());
    product["store"] = store_by_id(db, village, &store_id).await?;
    json_ok(product)
}

const STORE: &str = "SELECT s.id,s.slug,s.name,s.description,s.public_location,s.public_contact,s.pickup,s.pickup_instructions,
    s.created_at sort_key,s.updated_at, EXISTS(SELECT 1 FROM store_delivery d JOIN areas a ON a.id=d.area_id
      WHERE d.store_id=s.id AND d.active=1 AND a.active=1) delivery
    FROM stores s WHERE s.village_id=?1 AND s.status='active'";

async fn store_by_id(db: &D1Database, village: &str, store_id: &str) -> ApiResult<Value> {
    Ok(with_iso(
        one(
            db,
            &format!("{STORE} AND s.id=?2"),
            json!([village, store_id]),
        )
        .await?
        .ok_or(MISSING)?,
        &["updated_at"],
    ))
}

pub async fn stores(req: &Request, db: &D1Database, village: &str) -> ApiResult<Response> {
    let (key, id, limit) = cursor(req, 9_000_000_000_000_000)?;
    let sql = format!("{STORE} AND (s.created_at,s.id)<(?2,?3)
        AND (?4 IS NULL OR s.name LIKE ?4 ESCAPE '\\') ORDER BY s.created_at DESC,s.id DESC LIMIT ?5");
    let values = rows(
        db,
        &sql,
        json!([village, key, id, prefix(query(req, "q")?), limit + 1]),
    )
    .await?;
    list(
        values
            .into_iter()
            .map(|row| with_iso(row, &["updated_at"]))
            .collect(),
        limit,
    )
}

pub async fn store(db: &D1Database, village: &str, slug: &str) -> ApiResult<Response> {
    let value = one(
        db,
        &format!("{STORE} AND s.slug=?2"),
        json!([village, slug]),
    )
    .await?
    .ok_or(MISSING)?;
    json_ok(with_iso(value, &["updated_at"]))
}

pub async fn fulfillment(db: &D1Database, village: &str, store_id: &str) -> ApiResult<Response> {
    let mut store = store_by_id(db, village, store_id).await?;
    store["areas"] = json!(
        rows(
            db,
            "SELECT a.id,a.name,d.via_center,coalesce(a.latitude,parent.latitude) latitude,coalesce(a.longitude,parent.longitude) longitude,d.road_m,d.travel_min,d.effective_fee_idr fee_idr FROM store_delivery_rates d JOIN areas a ON a.id=d.area_id
        LEFT JOIN areas parent ON parent.id=a.parent_area_id
        WHERE d.store_id=? AND d.active=1 AND a.active=1 ORDER BY a.name",
            json!([store_id])
        )
        .await?
    );
    json_ok(store)
}

pub async fn categories(db: &D1Database, village: &str) -> ApiResult<Response> {
    json_ok(json!(rows(db,"SELECT id,slug,name FROM categories WHERE village_id=? AND active=1 ORDER BY sort_order,name",json!([village])).await?))
}

pub async fn areas(db: &D1Database, village: &str) -> ApiResult<Response> {
    let mut areas = rows(
        db,
        "SELECT a.id,a.name,a.bps_code,a.kemendagri_code,a.reference_road_m,a.reference_travel_min,
                a.latitude,a.longitude,parent.name parent_name,parent.bps_code parent_bps_code,
                (SELECT json_group_array(json_object('destination_id',r.destination_id,
                    'road_m',r.road_m,'travel_min',r.travel_min,'revision',r.revision,'updated_at',r.updated_at))
                 FROM direct_routes r JOIN areas dst ON dst.id=r.destination_id AND dst.active=1
                 WHERE r.village_id=a.village_id AND r.origin_id=a.id) AS direct_routes
         FROM areas a LEFT JOIN areas parent ON parent.id=a.parent_area_id
         WHERE a.village_id=? AND a.active=1 ORDER BY a.name",
        json!([village]),
    )
    .await?;
    for area in &mut areas {
        let routes = area["direct_routes"].as_str().ok_or(SERVICE)?;
        area["direct_routes"] = serde_json::from_str(routes).map_err(|_| SERVICE)?;
    }
    json_ok(json!(areas))
}

pub async fn sitemap(req: &Request, db: &D1Database, village: &str) -> ApiResult<Response> {
    let (key, id, limit) = cursor(req, 9_000_000_000_000_000)?;
    let values = rows(db,"WITH entries AS (
      SELECT 'p-'||p.id id,'/produk/'||p.slug path,p.updated_at sort_key,p.updated_at FROM products p
      JOIN stores s ON s.id=p.store_id WHERE p.village_id=?1 AND p.status='published' AND s.status='active'
      AND EXISTS(SELECT 1 FROM product_variants v WHERE v.product_id=p.id AND v.active=1)
      UNION ALL SELECT 's-'||id,'/toko/'||slug,updated_at,updated_at FROM stores WHERE village_id=?1 AND status='active'
      UNION ALL SELECT 'c-'||id,'/kategori/'||slug,0,NULL FROM categories WHERE village_id=?1 AND active=1
    ) SELECT * FROM entries WHERE (sort_key,id)<(?2,?3) ORDER BY sort_key DESC,id DESC LIMIT ?4",
        json!([village,key,id,limit+1])).await?;
    list(
        values
            .into_iter()
            .map(|row| with_iso(row, &["updated_at"]))
            .collect(),
        limit,
    )
}

pub async fn cart(
    req: &mut Request,
    env: &Env,
    db: &D1Database,
    village: &str,
) -> ApiResult<Response> {
    let ids: Vec<String> = body(req).await?;
    if ids.len() > 100 || ids.iter().any(|id| !pasar_application::valid_id(id)) {
        return Err(INVALID);
    }
    let values = rows(db,"SELECT v.id,v.label,v.price_idr,v.available_stock stock,p.slug,p.name,s.id store_id,s.name store_name,
      (SELECT m.object_key FROM product_images i JOIN media_objects m ON m.id=i.media_id WHERE i.product_id=p.id AND m.state='published' ORDER BY i.position LIMIT 1) image_key
      FROM product_variants v JOIN products p ON p.id=v.product_id JOIN stores s ON s.id=p.store_id
      WHERE p.village_id=?1 AND p.status='published' AND s.status='active' AND v.active=1
      AND v.id IN (SELECT value FROM json_each(?2))",json!([village,json!(ids).to_string()])).await?;
    json_ok(json!(
        values
            .into_iter()
            .map(|row| public_product(env, row))
            .collect::<Vec<_>>()
    ))
}
