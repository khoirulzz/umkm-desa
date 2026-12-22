use crate::{auth::User, http::*};
use serde_json::{Value, json};
use worker::*;

// Notification IDs include compound event keys separated by colons.
fn valid_notice_id(value: &str) -> bool {
    value.len() <= 160 && value.split(':').all(pasar_application::valid_id)
}

pub async fn notifications(
    req: &Request,
    env: &Env,
    db: &D1Database,
    village: &str,
    user: &User,
) -> ApiResult<Response> {
    let (key, id, limit) = cursor_with_id(req, 9_000_000_000_000_000, valid_notice_id)?;
    let result = rows(
        db,
        &format!("SELECT n.id,n.kind,n.resource_id,n.read_at,n.created_at,n.created_at sort_key,
            o.store_name_snapshot, {} FROM notifications n
            LEFT JOIN orders o ON n.kind GLOB 'order_*' AND o.id=n.resource_id AND o.village_id=n.village_id
              AND (o.buyer_id=n.user_id OR EXISTS(SELECT 1 FROM stores s WHERE s.id=o.store_id AND s.owner_id=n.user_id))
            WHERE n.village_id=?1 AND n.user_id=?2 AND (n.created_at,n.id)<(?3,?4)
            ORDER BY n.created_at DESC,n.id DESC LIMIT ?5",crate::orders::SUMMARY),
        json!([village, user.id, key, id, limit + 1]),
    )
    .await?;
    list(
        result
            .into_iter()
            .map(|row| {
                with_iso(
                    crate::orders::thumbnail(env, row),
                    &["read_at", "created_at"],
                )
            })
            .collect(),
        limit,
    )
}

pub async fn unread(db: &D1Database, village: &str, user: &User) -> ApiResult<Response> {
    json_ok(one(db,"SELECT count(*) unread FROM notifications WHERE village_id=? AND user_id=? AND read_at IS NULL",
        json!([village,user.id])).await?.ok_or(SERVICE)?)
}

pub async fn read(db: &D1Database, village: &str, user: &User, id: &str) -> ApiResult<Response> {
    // Decode only the delimiter in our generated IDs, never encoded path separators.
    let id = id.replace("%3A", ":").replace("%3a", ":");
    if !valid_notice_id(&id) {
        return Err(MISSING);
    }
    if write(db,"UPDATE notifications SET read_at=coalesce(read_at,?1) WHERE village_id=?2 AND user_id=?3 AND id=?4",
        json!([now(),village,user.id,id])).await?!=1 { return Err(MISSING); }
    json_ok(json!({"read":true}))
}

pub async fn report(
    req: &mut Request,
    db: &D1Database,
    village: &str,
    user: &User,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let kind = text(&data, "target_type", 4, 10)?;
    let description = text(&data, "description", 10, 1000)?;
    let target = data["target_id"].as_str();
    let sql=match kind {
        "store"=>"SELECT id FROM stores WHERE village_id=?1 AND id=?2 AND (status='active' OR owner_id=?3)",
        "product"=>"SELECT p.id FROM products p JOIN stores s ON s.id=p.store_id
            WHERE p.village_id=?1 AND p.id=?2 AND ((p.status='published' AND s.status='active') OR s.owner_id=?3)",
        "order"=>"SELECT o.id FROM orders o JOIN stores s ON s.id=o.store_id WHERE o.village_id=?1 AND o.id=?2 AND (o.buyer_id=?3 OR s.owner_id=?3)",
        "general" if target.is_none()=>"",
        _=>return Err(INVALID),
    };
    if !sql.is_empty()
        && one(
            db,
            sql,
            json!([village, require_id(target.ok_or(INVALID)?)?, user.id]),
        )
        .await?
        .is_none()
    {
        return Err(MISSING);
    }
    let time = now();
    let report_id = id()?;
    let count=write(db,"INSERT INTO reports(id,village_id,reporter_id,target_type,target_id,description,created_at,updated_at)
        SELECT ?1,?2,?3,?4,?5,?6,?7,?7 WHERE (SELECT count(*) FROM reports WHERE village_id=?2 AND reporter_id=?3 AND created_at>?7-3600000)<5",
        json!([report_id,village,user.id,kind,target,description,time])).await?;
    if count == 0 {
        return Err(ApiError::new(
            429,
            "RATE_LIMIT",
            "Terlalu banyak laporan. Coba lagi nanti.",
        ));
    }
    Ok(json_ok(json!({"id":report_id,"status":"open"}))?.with_status(201))
}
