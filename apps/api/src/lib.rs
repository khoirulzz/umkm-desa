mod account;
mod admin;
mod analytics;
mod auth;
mod catalog;
mod http;
mod media;
mod orders;
mod seller;

use http::*;
use pasar_domain::Actor;
use serde_json::json;
use worker::*;

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, ctx: Context) -> Result<Response> {
    let started = now();
    let request_id = id().unwrap_or_else(|_| "unavailable".into());
    let method = req.method();
    let route = req.path();
    let parts = route
        .strip_prefix("/api/v1/")
        .unwrap_or("")
        .split('/')
        .collect::<Vec<_>>();
    let mut response = match dispatch(&mut req, &env, &parts, &request_id).await {
        Ok(response) => response,
        Err(error) => error.response(&request_id)?,
    };
    if response.status_code() == 200
        && setting(&env, "ANALYTICS_ENABLED").as_deref() == Some("true")
    {
        let event = match (&method, parts.as_slice()) {
            (Method::Get, ["catalog", "products"]) => Some("catalog_view"),
            (Method::Get, ["catalog", "products", _]) => Some("product_view"),
            _ => None,
        };
        if let (Some(event), Ok(db), Some(village)) =
            (event, env.d1("DB"), setting(&env, "VILLAGE_SLUG"))
        {
            ctx.wait_until(async move {
                if analytics::record(&db, &village, event).await.is_err() {
                    console_error!("analytics event could not be counted");
                }
            });
        }
    }
    response.headers_mut().set("X-Request-Id", &request_id)?;
    response
        .headers_mut()
        .set("X-Content-Type-Options", "nosniff")?;
    if !response.headers().has("Cache-Control")? {
        response.headers_mut().set("Cache-Control", "no-store")?;
    }
    console_log!(
        "{}",
        json!({"request_id":request_id,"method":method.to_string(),
        "route":parts.iter().take(2).copied().collect::<Vec<_>>().join("/"),"status":response.status_code(),
        "elapsed_ms":now()-started,"environment":setting(&env,"ENVIRONMENT")})
    );
    Ok(response)
}

async fn limit(env: &Env, name: &str, key: &str) -> ApiResult<()> {
    if env.rate_limiter(name)?.limit(key.to_owned()).await?.success {
        Ok(())
    } else {
        Err(ApiError::new(
            429,
            "RATE_LIMIT",
            "Terlalu banyak permintaan. Coba lagi nanti.",
        ))
    }
}

async fn dispatch(
    req: &mut Request,
    env: &Env,
    path: &[&str],
    request_id: &str,
) -> ApiResult<Response> {
    let method = req.method();
    let db = env.d1("DB")?;
    let village = setting(env, "VILLAGE_SLUG").ok_or(SERVICE)?;
    match (&method, path) {
        (Method::Get, ["health"]) => return json_ok(json!({"status":"ok"})),
        (Method::Get, ["ready"]) => {
            one(
                &db,
                "SELECT id FROM villages WHERE slug=?",
                json!([village]),
            )
            .await?
            .ok_or(SERVICE)?;
            env.bucket("MEDIA_QUARANTINE")?;
            env.bucket("MEDIA_PUBLIC")?;
            return json_ok(json!({"status":"ready"}));
        }
        (Method::Get, ["config"]) => return json_ok(auth::public_config(env)),
        (Method::Get, ["catalog", "products"]) => {
            return catalog::products(req, env, &db, &village, None).await;
        }
        (Method::Get, ["catalog", "products", slug]) => {
            return catalog::product(env, &db, &village, slug).await;
        }
        (Method::Get, ["catalog", "stores"]) => return catalog::stores(req, &db, &village).await,
        (Method::Get, ["catalog", "stores", slug]) => {
            return catalog::store(&db, &village, slug).await;
        }
        (Method::Get, ["catalog", "stores", slug, "products"]) => {
            return catalog::products(req, env, &db, &village, Some(slug)).await;
        }
        (Method::Get, ["catalog", "fulfillment", store_id]) => {
            return catalog::fulfillment(&db, &village, store_id).await;
        }
        (Method::Get, ["catalog", "categories"]) => {
            return catalog::categories(&db, &village).await;
        }
        (Method::Get, ["catalog", "areas"]) => return catalog::areas(&db, &village).await,
        (Method::Get, ["catalog", "sitemap"]) => return catalog::sitemap(req, &db, &village).await,
        (Method::Get, ["media", village_key, store_key, file])
            if setting(env, "ENVIRONMENT").as_deref() == Some("local") =>
        {
            let key = format!("{village_key}/{store_key}/{file}");
            if one(&db,"SELECT m.id FROM media_objects m JOIN product_images i ON i.media_id=m.id
              JOIN products p ON p.id=i.product_id JOIN stores s ON s.id=p.store_id
              WHERE m.village_id=? AND m.object_key=? AND m.state='published' AND p.status='published' AND s.status='active'",
              json!([village,key])).await?.is_none() { return Err(MISSING); }
            return media::read(env, &key, true).await;
        }
        (Method::Post, ["analytics", "events"]) => {
            auth::origin(req, env)?;
            limit(
                env,
                "WRITE_LIMIT",
                &format!(
                    "analytics:{}",
                    req.headers().get("CF-Connecting-IP")?.unwrap_or_default()
                ),
            )
            .await?;
            return analytics::from_browser(req, env, &db, &village).await;
        }
        (Method::Post, ["catalog", "cart"]) => {
            auth::origin(req, env)?;
            limit(
                env,
                "WRITE_LIMIT",
                &format!(
                    "cart:{}",
                    req.headers().get("CF-Connecting-IP")?.unwrap_or_default()
                ),
            )
            .await?;
            return catalog::cart(req, env, &db, &village).await;
        }
        (Method::Post, ["auth", "session"]) => {
            auth::origin(req, env)?;
            limit(
                env,
                "AUTH_LIMIT",
                &format!(
                    "exchange:{}",
                    req.headers().get("CF-Connecting-IP")?.unwrap_or_default()
                ),
            )
            .await?;
            return auth::exchange(req, env, &db).await;
        }
        (_, ["catalog", ..] | ["config"] | ["health"] | ["ready"] | ["media", ..]) => {
            return Err(MISSING);
        }
        _ => {}
    }
    let user = auth::user(req, &db, &village).await?;
    if matches!(method, Method::Post | Method::Patch | Method::Delete) {
        auth::origin(req, env)?;
        auth::csrf(req, &user)?;
        limit(env, "WRITE_LIMIT", &format!("account:{}", user.id)).await?;
    }
    match (&method, path) {
        (Method::Get, ["me"]) => json_ok(auth::profile(&user)),
        (Method::Patch, ["me"]) => auth::update_profile(req, &db, &user).await,
        (Method::Delete, ["auth", "session"]) => auth::logout(&db, &user).await,
        (Method::Get, ["me", "store"]) => seller::store_profile(&db, &village, &user).await,
        (Method::Post, ["stores", "applications"]) => {
            seller::save_store(req, &db, &village, &user, true).await
        }
        (Method::Post, ["checkout", "quote"]) => {
            orders::quote(req, env, &db, &village, &user).await
        }
        (Method::Post, ["orders"]) => {
            orders::create(req, env, &db, &village, &user, request_id).await
        }
        (Method::Get, ["orders"]) => {
            orders::history(req, env, &db, &village, &user, Actor::Buyer).await
        }
        (Method::Get, ["orders", "recovery"]) => orders::recovery(req, &db, &village, &user).await,
        (Method::Get, ["orders", id]) => {
            orders::detail(&db, &village, &user, Actor::Buyer, id).await
        }
        (Method::Post, ["orders", id, "cancel"]) => {
            orders::transition(req, &db, &village, &user, Actor::Buyer, id, request_id).await
        }
        (Method::Get, ["notifications"]) => {
            account::notifications(req, env, &db, &village, &user).await
        }
        (Method::Get, ["notifications", "unread"]) => account::unread(&db, &village, &user).await,
        (Method::Post, ["notifications", id, "read"]) => {
            account::read(&db, &village, &user, id).await
        }
        (Method::Post, ["reports"]) => account::report(req, &db, &village, &user).await,
        (_, ["seller", resource, ..]) => {
            let read_only = method == Method::Get || matches!(*resource, "orders" | "summary");
            let store = seller::owned(&db, &village, &user, !read_only).await?;
            match (&method, path) {
                (Method::Patch, ["seller", "store"]) => {
                    seller::save_store(req, &db, &village, &user, false).await
                }
                (Method::Get, ["seller", "products"]) => seller::products(req, &db, &store).await,
                (Method::Post, ["seller", "products"]) => {
                    seller::save_product(req, &db, &store, &village, &user, None).await
                }
                (Method::Get, ["seller", "products", id]) => seller::product(&db, &store, id).await,
                (Method::Patch, ["seller", "products", id]) => {
                    seller::save_product(req, &db, &store, &village, &user, Some(id)).await
                }
                (Method::Post, ["seller", "products", id, action @ ("publish" | "archive")]) => {
                    seller::set_product_state(req, env, &db, &store, id, action).await
                }
                (Method::Post, ["seller", "variants", id, "adjust-stock"]) => {
                    seller::adjust(req, &db, &store, &user, id).await
                }
                (Method::Post, ["seller", "media"]) => {
                    media::upload(req, env, &db, &village, &store).await
                }
                (Method::Get, ["seller", "media", id]) => {
                    media::preview(env, &db, &store, id).await
                }
                (Method::Delete, ["seller", "media", id]) => media::delete(&db, &store, id).await,
                (Method::Get, ["seller", "orders"]) => {
                    orders::history(req, env, &db, &village, &user, Actor::Seller).await
                }
                (Method::Get, ["seller", "orders", id]) => {
                    orders::detail(&db, &village, &user, Actor::Seller, id).await
                }
                (Method::Post, ["seller", "orders", id, "transition"]) => {
                    orders::transition(req, &db, &village, &user, Actor::Seller, id, request_id)
                        .await
                }
                (Method::Get, ["seller", "summary"]) => seller::summary(req, &db, &store).await,
                _ => Err(MISSING),
            }
        }
        (_, ["admin", ..]) => {
            if !user.admin {
                return Err(FORBIDDEN);
            }
            match (&method, path) {
                (Method::Get, ["admin", "summary"]) => admin::summary(&db, &village).await,
                (Method::Get, ["admin", "analytics"]) => analytics::summary(&db, &village).await,
                (Method::Get, ["admin", resource]) => {
                    admin::records(req, &db, &village, resource).await
                }
                (Method::Get, ["admin", "store-applications", id]) => {
                    admin::reviews(&db, &village, id).await
                }
                (Method::Post, ["admin", "stores", id, "decision"]) => {
                    admin::decision(req, &db, &village, &user, ("store", id), request_id).await
                }
                (Method::Post, ["admin", "products", id, "moderate"]) => {
                    admin::decision(req, &db, &village, &user, ("product", id), request_id).await
                }
                (Method::Post, ["admin", "direct-routes"]) => {
                    admin::direct_route(req, &db, &village, &user, request_id).await
                }
                (Method::Post, ["admin", collection @ ("categories" | "areas")]) => {
                    admin::reference(req, &db, &village, &user, collection, None, request_id).await
                }
                (Method::Patch, ["admin", collection @ ("categories" | "areas"), id]) => {
                    admin::reference(req, &db, &village, &user, collection, Some(id), request_id)
                        .await
                }
                (Method::Patch, ["admin", "reports", id]) => {
                    admin::resolve(req, &db, &village, &user, id, request_id).await
                }
                (Method::Get, ["admin", "orders", id, "context"]) => {
                    orders::admin_context(&db, &village, &user, id).await
                }
                (Method::Post, ["admin", "orders", id, "cancel"]) => {
                    orders::transition(req, &db, &village, &user, Actor::Admin, id, request_id)
                        .await
                }
                _ => Err(MISSING),
            }
        }
        _ => Err(MISSING),
    }
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    if let Ok(db) = env.d1("DB") {
        match orders::expire(&db).await {
            Ok(count) => console_log!(
                "{}",
                json!({"job":"expiry","processed":count,"batch_full":count==30})
            ),
            Err(_) => console_error!("{}", json!({"job":"expiry","status":"error"})),
        }
        if media::cleanup(&env, &db).await.is_err() {
            console_error!("{}", json!({"job":"media_cleanup","status":"error"}));
        }
    }
}
