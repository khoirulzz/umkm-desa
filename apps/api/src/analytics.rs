use crate::http::*;
use serde_json::{Value, json};
use worker::*;

pub async fn record(db: &D1Database, village: &str, kind: &str) -> ApiResult<()> {
    write(
        db,
        "INSERT INTO daily_events(village_id,day_wib,event,count)
          VALUES (?,date(?/1000,'unixepoch','+7 hours'),?,1)
          ON CONFLICT(village_id,day_wib,event) DO UPDATE SET count=count+1",
        json!([village, now(), kind]),
    )
    .await?;
    Ok(())
}

pub async fn from_browser(
    req: &mut Request,
    env: &Env,
    db: &D1Database,
    village: &str,
) -> ApiResult<Response> {
    let data: Value = body(req).await?;
    let event = data["event"]
        .as_str()
        .filter(|event| matches!(*event, "cart_add" | "checkout_start"))
        .ok_or(INVALID)?;
    if setting(env, "ANALYTICS_ENABLED").as_deref() == Some("true") {
        record(db, village, event).await?;
    }
    json_ok(json!({"received":true}))
}

pub async fn summary(db: &D1Database, village: &str) -> ApiResult<Response> {
    let values = rows(db,"SELECT event,sum(count) count FROM daily_events
      WHERE village_id=? AND day_wib>=date(?/1000,'unixepoch','+7 hours','-29 days') GROUP BY event ORDER BY event",
      json!([village,now()])).await?;
    json_ok(json!(values))
}
