use crate::{auth::User, http::*, seller};
use serde_json::{Value, json};
use worker::*;

pub async fn records(
    req: &Request,
    db: &D1Database,
    village: &str,
    collection: &str,
) -> ApiResult<Response> {
    let (key, id, limit) = cursor(req, 9_000_000_000_000_000)?;
    let sql = match collection {
        "store-applications" => "SELECT id,name,slug,description,public_location,pickup,status,reason,version,created_at,created_at sort_key
            FROM stores WHERE village_id=?1 AND status='pending' AND (created_at,id)<(?2,?3) ORDER BY created_at DESC,id DESC LIMIT ?4",
        "stores" => "SELECT id,name,slug,description,public_location,pickup,status,reason,version,created_at,created_at sort_key
            FROM stores WHERE village_id=?1 AND (created_at,id)<(?2,?3) ORDER BY created_at DESC,id DESC LIMIT ?4",
        "products" => "SELECT p.id,p.name,p.slug,p.description,p.status,p.version,p.reason,p.created_at,p.created_at sort_key,s.name store_name
            FROM products p JOIN stores s ON s.id=p.store_id WHERE p.village_id=?1 AND (p.created_at,p.id)<(?2,?3)
            ORDER BY p.created_at DESC,p.id DESC LIMIT ?4",
        "reports" => "SELECT id,target_type,target_id,description,status,resolution,created_at,created_at sort_key
            FROM reports WHERE village_id=?1 AND (created_at,id)<(?2,?3) ORDER BY created_at DESC,id DESC LIMIT ?4",
        "audit" => "SELECT id,actor_id,action,entity_type,entity_id,request_id,reason,created_at,created_at sort_key
            FROM audit_logs WHERE village_id=?1 AND (created_at,id)<(?2,?3) ORDER BY created_at DESC,id DESC LIMIT ?4",
        "categories" => "SELECT id,name,slug,active,sort_order,0 sort_key FROM categories WHERE village_id=?1 AND (0,id)<(?2,?3)
            ORDER BY id DESC LIMIT ?4",
        "areas" => "SELECT id,name,active,0 sort_key FROM areas WHERE village_id=?1 AND (0,id)<(?2,?3) ORDER BY id DESC LIMIT ?4",
        _ => return Err(MISSING),
    };
    list(
        rows(db, sql, json!([village, key, id, limit + 1]))
            .await?
            .into_iter()
            .map(|row| with_iso(row, &["created_at"]))
            .collect(),
        limit,
    )
}

pub async fn reviews(db: &D1Database, village: &str, target: &str) -> ApiResult<Response> {
    let mut result=one(db,"SELECT id,slug,name,description,public_location,pickup,pickup_instructions,status,reason,version
      FROM stores WHERE village_id=? AND id=?",json!([village,target])).await?.ok_or(MISSING)?;
    result["areas"] = json!(
        rows(
            db,
            "SELECT a.name,d.effective_fee_idr fee_idr FROM store_delivery_rates d JOIN areas a ON a.id=d.area_id
      WHERE d.store_id=? AND d.active=1 ORDER BY a.name",
            json!([target])
        )
        .await?
    );
    result["reviews"]=json!(rows(db,"SELECT decision,reason,created_at FROM store_reviews WHERE store_id=? ORDER BY created_at DESC LIMIT 25",
      json!([target])).await?.into_iter().map(|row| with_iso(row,&["created_at"])).collect::<Vec<_>>());
    json_ok(result)
}

pub async fn decision(
    req: &mut Request,
    db: &D1Database,
    village: &str,
    user: &User,
    target: (&str, &str),
    request_id: &str,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let action = text(&data, "action", 4, 16)?;
    let reason = data["reason"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if reason
        .is_some_and(|value| value.chars().count() > 300 || value.chars().any(char::is_control))
        || (matches!(action, "reject" | "suspend" | "block" | "unblock") && reason.is_none())
    {
        return Err(INVALID);
    }
    let version = integer(&data, "version", 1, i32::MAX.into())?;
    let (entity, target_id) = target;
    let (current, next) = match (entity, action) {
        ("store", "approve") => ("pending", "active"),
        ("store", "reject") => ("pending", "rejected"),
        ("store", "suspend") => ("active", "suspended"),
        ("store", "reinstate") => ("suspended", "active"),
        ("product", "block") => ("published", "blocked"),
        ("product", "unblock") => ("blocked", "draft"),
        _ => return Err(INVALID),
    };
    let table = if entity == "store" {
        "stores"
    } else {
        "products"
    };
    if one(
        db,
        &format!("SELECT id FROM {table} WHERE id=? AND village_id=?"),
        json!([target_id, village]),
    )
    .await?
    .is_none()
    {
        return Err(MISSING);
    }
    let time = now();
    let command = id()?;
    let mut statements = vec![
        stmt(
            db,
            &format!(
                "UPDATE {table} SET status=?,reason=?,version=version+1,updated_at=?
            WHERE id=? AND village_id=? AND version=? AND status=?"
            ),
            json!([next, reason, time, target_id, village, version, current]),
        )?,
        stmt(
            db,
            "INSERT INTO write_guards SELECT ?,changes()",
            json!([command]),
        )?,
        audit(db, village, &user.id, target, action, request_id, reason)?,
    ];
    if entity == "store" {
        statements.push(stmt(
            db,
            "INSERT INTO store_reviews VALUES (?,?,?,?,?,?)",
            json!([id()?, target_id, user.id, action, reason, time]),
        )?);
    } else {
        statements.push(stmt(db,"INSERT INTO notifications(id,village_id,user_id,event_key,kind,resource_id,created_at)
            SELECT ?1,?2,s.owner_id,?1,?3,p.id,?4 FROM products p JOIN stores s ON s.id=p.store_id WHERE p.id=?5",
            json!([id()?,village,format!("product_{next}"),time,target_id]))?);
    }
    statements.push(stmt(
        db,
        "DELETE FROM write_guards WHERE id=?",
        json!([command]),
    )?);
    seller::batch(db, statements).await?;
    json_ok(json!({"id":target_id,"status":next,"version":version+1}))
}

pub async fn reference(
    req: &mut Request,
    db: &D1Database,
    village: &str,
    user: &User,
    collection: &str,
    target: Option<&str>,
    request_id: &str,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let name = text(&data, "name", 2, 100)?;
    let active = data["active"].as_bool().ok_or(INVALID)?;
    let categories = collection == "categories";
    let new_id;
    let key = match target {
        Some(id) => id,
        None => {
            new_id = id()?;
            &new_id
        }
    };
    let sorting = if categories {
        integer(&data, "sort_order", 0, 10000)?
    } else {
        0
    };
    let change = match (categories, target) {
        (true, None) => {
            let slug = slug(name);
            require_id(&slug)?;
            stmt(
                db,
                "INSERT INTO categories(id,village_id,slug,name,sort_order,active) VALUES (?,?,?,?,?,?)",
                json!([key, village, slug, name, sorting, active]),
            )?
        }
        (true, Some(_)) => stmt(
            db,
            "UPDATE categories SET name=?,sort_order=?,active=? WHERE village_id=? AND id=?",
            json!([name, sorting, active, village, key]),
        )?,
        (false, None) => stmt(
            db,
            "INSERT INTO areas(id,village_id,name,active) VALUES (?,?,?,?)",
            json!([key, village, name, active]),
        )?,
        (false, Some(_)) => stmt(
            db,
            "UPDATE areas SET name=?,active=? WHERE village_id=? AND id=?",
            json!([name, active, village, key]),
        )?,
    };
    let command = id()?;
    let action = if target.is_some() { "edit" } else { "create" };
    seller::batch(
        db,
        vec![
            change,
            stmt(
                db,
                "INSERT INTO write_guards SELECT ?,changes()",
                json!([command]),
            )?,
            audit(
                db,
                village,
                &user.id,
                (collection, key),
                action,
                request_id,
                None,
            )?,
            stmt(db, "DELETE FROM write_guards WHERE id=?", json!([command]))?,
        ],
    )
    .await?;
    json_ok(json!({"id":key,"name":name,"active":active}))
}

pub async fn resolve(
    req: &mut Request,
    db: &D1Database,
    village: &str,
    user: &User,
    target: &str,
    request_id: &str,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let status = text(&data, "status", 4, 12)?;
    if !matches!(status, "reviewing" | "resolved") {
        return Err(INVALID);
    }
    let resolution = text(&data, "resolution", 3, 600)?;
    let command = id()?;
    seller::batch(db,vec![
        stmt(db,"UPDATE reports SET status=?,resolution=?,updated_at=? WHERE village_id=? AND id=? AND status<>'resolved'",json!([status,resolution,now(),village,target]))?,
        stmt(db,"INSERT INTO write_guards SELECT ?,changes()",json!([command]))?,
        audit(db,village,&user.id,("report",target),status,request_id,None)?,
        stmt(db,"DELETE FROM write_guards WHERE id=?",json!([command]))?,
    ]).await?;
    json_ok(json!({"id":target,"status":status}))
}

pub async fn summary(db: &D1Database, village: &str) -> ApiResult<Response> {
    json_ok(one(db,"SELECT
      (SELECT count(*) FROM stores WHERE village_id=?1 AND status='pending') pending,
      (SELECT count(*) FROM stores WHERE village_id=?1 AND status='active') stores,
      (SELECT count(*) FROM products p JOIN stores s ON s.id=p.store_id WHERE p.village_id=?1 AND p.status='published' AND s.status='active') products,
      (SELECT count(*) FROM reports WHERE village_id=?1 AND status<>'resolved') reports,
      (SELECT count(*) FROM orders WHERE village_id=?1 AND status IN ('pending','accepted','preparing','ready_for_pickup','out_for_delivery')) processing,
      (SELECT coalesce(sum(p.amount_idr),0) FROM orders o JOIN payments p ON p.order_id=o.id WHERE o.village_id=?1 AND p.status='paid') sales_idr",
      json!([village])).await?.ok_or(SERVICE)?)
}

pub async fn direct_route(
    req: &mut Request,
    db: &D1Database,
    village: &str,
    user: &User,
    request_id: &str,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let origin = require_id(text(&data, "origin_id", 1, 80)?)?;
    let destination = require_id(text(&data, "destination_id", 1, 80)?)?;
    let remove = data["remove"].as_bool().ok_or(INVALID)?;
    let previous = data["revision"].as_str().unwrap_or("");
    if origin == destination || (remove && previous.is_empty()) {
        return Err(INVALID);
    }
    let revision = id()?;
    let change = if remove {
        stmt(
            db,
            "DELETE FROM direct_routes WHERE village_id=? AND origin_id=? AND destination_id=? AND revision=?",
            json!([village, origin, destination, previous]),
        )?
    } else {
        let meters = integer(&data, "road_m", 100, 100000)?;
        let minutes = integer(&data, "travel_min", 1, 360)?;
        stmt(
            db,
            "INSERT INTO direct_routes (village_id,origin_id,destination_id,road_m,travel_min,revision,updated_at)
             SELECT ?1,src.id,dst.id,?4,?5,?6,?7
             FROM areas src JOIN areas parent ON parent.id=src.parent_area_id
             JOIN areas dst ON dst.village_id=src.village_id
             WHERE src.village_id=?1 AND src.id=?2 AND dst.id=?3 AND src.active=1 AND dst.active=1
               AND parent.bps_code='3326020013'
               AND (?8='' OR EXISTS (SELECT 1 FROM direct_routes
                    WHERE village_id=?1 AND origin_id=?2 AND destination_id=?3 AND revision=?8))
             ON CONFLICT(village_id,origin_id,destination_id) DO UPDATE SET
               road_m=excluded.road_m, travel_min=excluded.travel_min,
               revision=excluded.revision, updated_at=excluded.updated_at
             WHERE direct_routes.revision=?8",
            json!([village, origin, destination, meters, minutes, revision, now(), previous]),
        )?
    };
    let action = if remove { "remove" } else { "save" };
    let pair = format!("{origin}/{destination}");
    seller::batch(
        db,
        vec![
            change,
            stmt(
                db,
                "INSERT INTO write_guards SELECT ?,changes()",
                json!([revision]),
            )?,
            audit(
                db,
                village,
                &user.id,
                ("direct_route", &pair),
                action,
                request_id,
                None,
            )?,
            stmt(db, "DELETE FROM write_guards WHERE id=?", json!([revision]))?,
        ],
    )
    .await?;
    json_ok(json!({"revision":revision}))
}
