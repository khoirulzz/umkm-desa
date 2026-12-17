use crate::http::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use worker::*;

pub const SESSION_COOKIE: &str = "__Host-pasar_session";
pub const CSRF_COOKIE: &str = "__Host-pasar_csrf";

#[derive(Clone)]
pub struct User {
    pub id: String,
    pub display_name: String,
    pub phone: Option<String>,
    pub admin: bool,
    pub token_hash: String,
    pub csrf: String,
}

pub fn hash(value: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(value.as_ref()))
}

fn random_token() -> ApiResult<String> {
    let mut data = [0; 32];
    crypto()?
        .get_random_values_with_u8_array(&mut data)
        .map_err(|_| SERVICE)?;
    Ok(URL_SAFE_NO_PAD.encode(data))
}

fn cookie(req: &Request, name: &str) -> ApiResult<Option<String>> {
    Ok(req.headers().get("Cookie")?.and_then(|value| {
        value
            .split(';')
            .filter_map(|item| item.trim().split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, token)| token.to_owned())
    }))
}

pub async fn user(req: &Request, db: &D1Database, village: &str) -> ApiResult<User> {
    let token = cookie(req, SESSION_COOKIE)?
        .filter(|token| token.len() == 43)
        .ok_or(AUTH)?;
    let token_hash = hash(token);
    let value = one(db, "SELECT u.id,u.display_name,u.phone_private,s.csrf_token_hash,
        EXISTS(SELECT 1 FROM village_roles WHERE village_id=?1 AND user_id=u.id AND role='admin') AS admin
        FROM sessions s JOIN users u ON u.id=s.user_id
        WHERE s.token_hash=?2 AND s.expires_at>?3 AND s.revoked_at IS NULL AND u.status='active'",
        json!([village,token_hash,now()])).await?.ok_or(AUTH)?;
    Ok(User {
        id: string(&value, "id"),
        display_name: string(&value, "display_name"),
        phone: value["phone_private"].as_str().map(str::to_owned),
        admin: value["admin"] == 1,
        token_hash,
        csrf: string(&value, "csrf_token_hash"),
    })
}

pub fn origin(req: &Request, env: &Env) -> ApiResult<()> {
    let expected = match setting(env, "APP_ORIGIN") {
        Some(origin) => origin,
        None if setting(env, "ENVIRONMENT").as_deref() == Some("local") => {
            req.url()?.origin().ascii_serialization()
        }
        None => return Err(SERVICE),
    };
    if req.headers().get("Origin")?.as_deref() == Some(&expected) {
        Ok(())
    } else {
        Err(FORBIDDEN)
    }
}

pub fn csrf(req: &Request, user: &User) -> ApiResult<()> {
    let token = req
        .headers()
        .get("X-CSRF-Token")?
        .filter(|value| value.len() == 43)
        .ok_or(FORBIDDEN)?;
    if hash(token).as_bytes().ct_eq(user.csrf.as_bytes()).into() {
        Ok(())
    } else {
        Err(FORBIDDEN)
    }
}

pub fn public_config(env: &Env) -> Value {
    let config = match (
        setting(env, "FIREBASE_API_KEY"),
        setting(env, "FIREBASE_AUTH_DOMAIN"),
        setting(env, "IDENTITY_AUDIENCE"),
    ) {
        (Some(key), Some(domain), Some(project)) => {
            json!({"apiKey":key,"authDomain":domain,"projectId":project})
        }
        _ => Value::Null,
    };
    json!({"identity": config, "sid_url":setting(env,"SID_URL"), "support_url":setting(env,"SUPPORT_URL")})
}

pub fn profile(user: &User) -> Value {
    json!({"id":user.id,"display_name":user.display_name,"phone":user.phone,"admin":user.admin})
}

pub async fn update_profile(
    req: &mut Request,
    db: &D1Database,
    user: &User,
) -> ApiResult<Response> {
    let value: Value = body(req).await?;
    let name = text(&value, "display_name", 2, 80)?;
    let phone = value["phone"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if phone.is_some_and(|phone| !pasar_application::valid_phone(phone)) {
        return Err(INVALID);
    }
    write(
        db,
        "UPDATE users SET display_name=?,phone_private=? WHERE id=?",
        json!([name, phone, user.id]),
    )
    .await?;
    json_ok(json!({"id":user.id,"display_name":name,"phone":phone,"admin":user.admin}))
}

pub async fn exchange(req: &mut Request, env: &Env, db: &D1Database) -> ApiResult<Response> {
    let body: Value = body(req).await?;
    let token = text(&body, "id_token", 30, 8192).map_err(|_| AUTH)?;
    let project = setting(env, "IDENTITY_AUDIENCE").ok_or(SERVICE)?;
    let issuer = setting(env, "IDENTITY_ISSUER").ok_or(SERVICE)?;
    let api_key = setting(env, "FIREBASE_API_KEY").ok_or(SERVICE)?;
    if issuer != format!("https://securetoken.google.com/{project}") {
        return Err(SERVICE);
    }
    let parts = token.split('.').collect::<Vec<_>>();
    if parts.len() != 3 {
        return Err(AUTH);
    }
    let decode = |part: &str| -> ApiResult<Value> {
        let raw = URL_SAFE_NO_PAD.decode(part).map_err(|_| AUTH)?;
        serde_json::from_slice(&raw).map_err(|_| AUTH)
    };
    let header = decode(parts[0])?;
    let claims = decode(parts[1])?;
    let subject = claims["sub"]
        .as_str()
        .filter(|sub| !sub.is_empty() && sub.len() <= 128)
        .ok_or(AUTH)?;
    let timestamp = now();
    if header["alg"] != "RS256"
        || header["kid"].as_str().is_none_or(str::is_empty)
        || claims["iss"] != issuer
        || claims["aud"] != project
        || claims["exp"]
            .as_i64()
            .is_none_or(|time| time <= timestamp / 1000)
        || claims["iat"]
            .as_i64()
            .is_none_or(|time| time > timestamp / 1000)
        || claims["auth_time"]
            .as_i64()
            .is_none_or(|time| time > timestamp / 1000)
    {
        return Err(AUTH);
    }

    // Identity Toolkit verifies the actual signed token against the configured Firebase project.
    let mut endpoint = Url::parse("https://identitytoolkit.googleapis.com/v1/accounts:lookup")
        .map_err(|_| SERVICE)?;
    endpoint.query_pairs_mut().append_pair("key", &api_key);
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    let outbound = Request::new_with_init(
        endpoint.as_str(),
        RequestInit::new()
            .with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(json!({"idToken":token}).to_string().into())),
    )?;
    let mut response = Fetch::Request(outbound).send().await?;
    if response.status_code() == 400 || response.status_code() == 401 {
        return Err(AUTH);
    }
    if response.status_code() != 200 {
        return Err(SERVICE);
    }
    let result: Value = response.json().await?;
    let account = &result["users"][0];
    let provider = claims["firebase"]["sign_in_provider"].as_str();
    if account["localId"] != subject
        || account["disabled"] == true
        || account["emailVerified"] != true
        || !matches!(provider, Some("google.com" | "password"))
        || account["validSince"]
            .as_str()
            .and_then(|value| value.parse::<i64>().ok())
            .is_some_and(|valid_since| {
                claims["auth_time"].as_i64().unwrap_or_default() < valid_since
            })
    {
        return Err(AUTH);
    }
    let random_id = id()?;
    let name = account["displayName"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("Pembeli")
        .chars()
        .filter(|character| !character.is_control())
        .take(80)
        .collect::<String>();
    let session = random_token()?;
    let csrf = random_token()?;
    let expires = timestamp + 7 * 24 * 60 * 60 * 1000;
    let mut batch = vec![
        stmt(
            db,
            "INSERT INTO users(id,display_name) SELECT ?1,?2
            WHERE NOT EXISTS(SELECT 1 FROM identities WHERE issuer=?3 AND subject=?4)",
            json!([random_id, name, issuer, subject]),
        )?,
        stmt(
            db,
            "INSERT INTO identities(issuer,subject,user_id) SELECT ?1,?2,?3
            WHERE EXISTS(SELECT 1 FROM users WHERE id=?3)",
            json!([issuer, subject, random_id]),
        )?,
        stmt(
            db,
            "INSERT INTO sessions(token_hash,user_id,csrf_token_hash,expires_at)
            SELECT ?1,i.user_id,?2,?3 FROM identities i JOIN users u ON u.id=i.user_id
            WHERE i.issuer=?4 AND i.subject=?5 AND u.status='active'",
            json!([hash(&session), hash(&csrf), expires, issuer, subject]),
        )?,
    ];
    if let Some(prior) = cookie(req, SESSION_COOKIE)? {
        batch.push(stmt(
            db,
            "UPDATE sessions SET revoked_at=? WHERE token_hash=? AND revoked_at IS NULL",
            json!([timestamp, hash(prior)]),
        )?);
    }
    let results = db.batch(batch).await?;
    if results[2].meta()?.and_then(|meta| meta.changes) != Some(1) {
        return Err(FORBIDDEN);
    }
    let mut response = json_ok(json!({"signed_in":true}))?;
    set_cookie(&mut response, SESSION_COOKIE, &session, 604800, true)?;
    set_cookie(&mut response, CSRF_COOKIE, &csrf, 604800, false)?;
    Ok(response)
}

pub async fn logout(db: &D1Database, user: &User) -> ApiResult<Response> {
    write(
        db,
        "UPDATE sessions SET revoked_at=? WHERE token_hash=?",
        json!([now(), user.token_hash]),
    )
    .await?;
    let mut response = json_ok(json!({"signed_in":false}))?;
    set_cookie(&mut response, SESSION_COOKIE, "", 0, true)?;
    set_cookie(&mut response, CSRF_COOKIE, "", 0, false)?;
    Ok(response)
}

fn set_cookie(
    response: &mut Response,
    name: &str,
    token: &str,
    max_age: u32,
    http_only: bool,
) -> ApiResult<()> {
    let protection = if http_only { "; HttpOnly" } else { "" };
    response.headers_mut().append(
        "Set-Cookie",
        &format!("{name}={token}; Path=/; Secure; SameSite=Lax; Max-Age={max_age}{protection}"),
    )?;
    Ok(())
}
