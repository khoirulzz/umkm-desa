use crate::{http::*, seller};
use image::{ImageFormat, ImageReader, Limits, codecs::jpeg::JpegEncoder};
use serde_json::{Value, json};
use std::io::Cursor;
use worker::*;

pub async fn upload(
    req: &mut Request,
    env: &Env,
    db: &D1Database,
    village: &str,
    store: &Value,
) -> ApiResult<Response> {
    let buffer = bytes(req, 2_097_152).await?;
    let format = image::guess_format(&buffer).map_err(|_| INVALID)?;
    if !matches!(
        format,
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP
    ) {
        return Err(INVALID);
    }
    let mut reader = ImageReader::with_format(Cursor::new(buffer), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(1600);
    limits.max_image_height = Some(1600);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|_| INVALID)?.into_rgb8();
    let mut sanitized = Vec::new();
    JpegEncoder::new_with_quality(&mut sanitized, 82)
        .encode_image(&decoded)
        .map_err(|_| INVALID)?;
    if sanitized.len() > 2_097_152 {
        return Err(INVALID);
    }
    let media_id = id()?;
    let key = format!(
        "{village}/{}/{media_id}.jpg",
        store["id"].as_str().ok_or(SERVICE)?
    );
    let quarantine = env.bucket("MEDIA_QUARANTINE")?;
    quarantine
        .put(&key, sanitized.clone())
        .http_metadata(HttpMetadata {
            content_type: Some("image/jpeg".into()),
            ..Default::default()
        })
        .execute()
        .await?;
    let result = write(
        db,
        "INSERT INTO media_objects VALUES (?,?,?,?,'staging','image/jpeg',?,?,?)",
        json!([
            media_id,
            village,
            store["id"],
            key,
            sanitized.len(),
            crate::auth::hash(&sanitized),
            now() + 7 * 86_400_000
        ]),
    )
    .await;
    if result.is_err() {
        let _ = quarantine.delete(&key).await;
        return Err(SERVICE);
    }
    Ok(json_ok(
        json!({"media_id":media_id,"preview_url":format!("/api/v1/seller/media/{media_id}")}),
    )?
    .with_status(201))
}

pub async fn promote(env: &Env, key: &str) -> ApiResult<()> {
    let quarantine = env.bucket("MEDIA_QUARANTINE")?;
    let object = quarantine.get(key).execute().await?.ok_or(SERVICE)?;
    let payload = object.body().ok_or(SERVICE)?.bytes().await?;
    env.bucket("MEDIA_PUBLIC")?
        .put(key, payload)
        .http_metadata(HttpMetadata {
            content_type: Some("image/jpeg".into()),
            cache_control: Some("public, max-age=31536000, immutable".into()),
            ..Default::default()
        })
        .execute()
        .await?;
    Ok(())
}

pub fn same_origin_enabled(env: &Env) -> bool {
    allows_same_origin(setting(env, "ENVIRONMENT").as_deref())
}

fn allows_same_origin(environment: Option<&str>) -> bool {
    matches!(environment, Some("local" | "staging"))
}

#[cfg(test)]
mod same_origin_tests {
    use super::allows_same_origin;

    #[test]
    fn allowed_only_in_local_and_staging() {
        assert!(allows_same_origin(Some("local")));
        assert!(allows_same_origin(Some("staging")));
        assert!(!allows_same_origin(Some("production")));
        assert!(!allows_same_origin(Some("preview")));
        assert!(!allows_same_origin(None));
    }
}

pub async fn read(env: &Env, key: &str, public: bool) -> ApiResult<Response> {
    let bucket = if public {
        "MEDIA_PUBLIC"
    } else {
        "MEDIA_QUARANTINE"
    };
    let object = env
        .bucket(bucket)?
        .get(key)
        .execute()
        .await?
        .ok_or(MISSING)?;
    let payload = object.body().ok_or(MISSING)?.stream()?;
    let mut response = Response::from_stream(payload)?;
    response.headers_mut().set("Content-Type", "image/jpeg")?;
    if public {
        let cache = if setting(env, "ENVIRONMENT").as_deref() == Some("staging") {
            "private, no-store"
        } else {
            "public, max-age=31536000, immutable"
        };
        response.headers_mut().set("Cache-Control", cache)?;
    }
    Ok(response)
}

pub async fn preview(
    env: &Env,
    db: &D1Database,
    store: &Value,
    media_id: &str,
) -> ApiResult<Response> {
    let media = one(
        db,
        "SELECT object_key,state FROM media_objects WHERE store_id=? AND id=? AND state<>'orphan'",
        json!([store["id"], media_id]),
    )
    .await?
    .ok_or(MISSING)?;
    let mut response = read(
        env,
        media["object_key"].as_str().ok_or(SERVICE)?,
        media["state"] == "published",
    )
    .await?;
    response
        .headers_mut()
        .set("Cache-Control", "private, no-store")?;
    Ok(response)
}

pub async fn delete(db: &D1Database, store: &Value, media_id: &str) -> ApiResult<Response> {
    let count = write(
        db,
        "UPDATE media_objects SET state='orphan',expires_at=?1 WHERE store_id=?2 AND id=?3
        AND NOT EXISTS(SELECT 1 FROM product_images WHERE media_id=?3)",
        json!([now() + 86_400_000, store["id"], media_id]),
    )
    .await?;
    if count != 1 {
        return Err(STALE);
    }
    json_ok(json!({"removed":true}))
}

pub async fn cleanup(env: &Env, db: &D1Database) -> ApiResult<()> {
    let time = now();
    let candidates=rows(db,"SELECT id,object_key,state FROM media_objects
      WHERE expires_at<=?1 AND state IN ('staging','orphan') AND NOT EXISTS(SELECT 1 FROM product_images WHERE media_id=media_objects.id)
      ORDER BY expires_at,id LIMIT 10",json!([time])).await?;
    let quarantine = env.bucket("MEDIA_QUARANTINE")?;
    let public = env.bucket("MEDIA_PUBLIC")?;
    for candidate in candidates {
        let key = candidate["object_key"].as_str().ok_or(SERVICE)?;
        let changed = write(
            db,
            "UPDATE media_objects SET state='orphan' WHERE id=?1 AND expires_at<=?2
           AND NOT EXISTS(SELECT 1 FROM product_images WHERE media_id=?1)",
            json!([candidate["id"], time]),
        )
        .await?;
        if changed == 1 {
            quarantine.delete(key).await?;
            public.delete(key).await?;
            seller::batch(
                db,
                vec![stmt(
                    db,
                    "DELETE FROM media_objects WHERE id=? AND state='orphan'",
                    json!([candidate["id"]]),
                )?],
            )
            .await?;
        }
    }
    Ok(())
}
