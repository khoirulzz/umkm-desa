use chrono::{DateTime, SecondsFormat, Utc};
use futures_util::StreamExt;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wasm_bindgen::{JsCast, JsValue};
use worker::*;

pub type ApiResult<T> = std::result::Result<T, ApiError>;

pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
    pub message: &'static str,
    pub fields: Option<Value>,
}

impl ApiError {
    pub const fn new(status: u16, code: &'static str, message: &'static str) -> Self {
        Self {
            status,
            code,
            message,
            fields: None,
        }
    }
    pub fn response(self, request_id: &str) -> Result<Response> {
        let retry = self.status == 429;
        let mut response = Response::from_json(&json!({"error":{
            "code":self.code,"message":self.message,"fields":self.fields.unwrap_or_else(|| json!({})),
            "request_id":request_id
        }}))?.with_status(self.status);
        if retry {
            response.headers_mut().set("Retry-After", "60")?;
        }
        Ok(response)
    }
}

pub const BAD: ApiError = ApiError::new(400, "BAD_REQUEST", "Permintaan tidak dapat dibaca.");
pub const INVALID: ApiError =
    ApiError::new(422, "VALIDATION_ERROR", "Periksa kembali data yang diisi.");
pub const AUTH: ApiError = ApiError::new(401, "AUTH_REQUIRED", "Masuk untuk melanjutkan.");
pub const FORBIDDEN: ApiError =
    ApiError::new(403, "FORBIDDEN", "Halaman ini tidak tersedia untuk akunmu.");
pub const MISSING: ApiError = ApiError::new(404, "NOT_FOUND", "Halaman ini tidak tersedia.");
pub const STALE: ApiError = ApiError::new(
    409,
    "VERSION_CONFLICT",
    "Data sudah berubah. Muat ulang dan periksa kembali.",
);
pub const SERVICE: ApiError = ApiError::new(
    503,
    "UNAVAILABLE",
    "Layanan sedang tidak tersedia. Coba lagi.",
);

impl From<worker::Error> for ApiError {
    fn from(_: worker::Error) -> Self {
        SERVICE
    }
}

pub fn now() -> i64 {
    js_sys::Date::now() as i64
}

pub fn iso(timestamp: i64) -> String {
    DateTime::<Utc>::from_timestamp_millis(timestamp)
        .map(|time| time.to_rfc3339_opts(SecondsFormat::Millis, true))
        .unwrap_or_default()
}

pub fn with_iso(mut value: Value, fields: &[&str]) -> Value {
    for name in fields {
        if let Some(timestamp) = value[*name].as_i64() {
            value[*name] = json!(iso(timestamp));
        }
    }
    value
}

pub fn id() -> ApiResult<String> {
    Ok(crypto()?.random_uuid())
}

pub fn crypto() -> ApiResult<web_sys::Crypto> {
    js_sys::global()
        .unchecked_into::<web_sys::WorkerGlobalScope>()
        .crypto()
        .map_err(|_| SERVICE)
}

pub fn setting(env: &Env, key: &str) -> Option<String> {
    env.var(key)
        .ok()
        .map(|value| value.to_string())
        .filter(|value| !value.is_empty())
}

pub fn json_ok(value: Value) -> ApiResult<Response> {
    Ok(Response::from_json(&json!({"data":value}))?)
}

pub fn list(mut values: Vec<Value>, limit: usize) -> ApiResult<Response> {
    let next = if values.len() > limit {
        values.truncate(limit);
        Some(encode_cursor(&values[limit - 1]))
    } else {
        None
    };
    Ok(Response::from_json(
        &json!({"data":values,"page":{"next_cursor":next}}),
    )?)
}

pub fn encode_cursor(value: &Value) -> String {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    URL_SAFE_NO_PAD.encode(json!([value["sort_key"], value["id"]]).to_string())
}

pub fn cursor(req: &Request, default_key: i64) -> ApiResult<(i64, String, usize)> {
    cursor_with_id(req, default_key, pasar_application::valid_id)
}

pub fn cursor_with_id(
    req: &Request,
    default_key: i64,
    valid_id: impl Fn(&str) -> bool,
) -> ApiResult<(i64, String, usize)> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let url = req.url()?;
    let mut key = default_key;
    let mut id = String::new();
    let mut limit = 20;
    for (name, value) in url.query_pairs() {
        match name.as_ref() {
            "cursor" if !value.is_empty() => {
                if value.len() > 256 {
                    return Err(BAD);
                }
                let decoded = URL_SAFE_NO_PAD.decode(value.as_ref()).map_err(|_| BAD)?;
                (key, id) = serde_json::from_slice(&decoded).map_err(|_| BAD)?;
                if !valid_id(&id) {
                    return Err(BAD);
                }
            }
            "limit" => {
                limit = value
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=50).contains(n))
                    .ok_or(BAD)?
            }
            _ => {}
        }
    }
    Ok((key, id, limit))
}

pub async fn bytes(req: &mut Request, max: usize) -> ApiResult<Vec<u8>> {
    let oversized = ApiError::new(413, "BODY_TOO_LARGE", "Ukuran data melebihi batas.");
    if req
        .headers()
        .get("Content-Length")?
        .and_then(|value| value.parse::<usize>().ok())
        .is_some_and(|value| value > max)
    {
        return Err(oversized);
    }
    let mut stream = req.stream().map_err(|_| BAD)?;
    let mut buffer = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| BAD)?;
        if buffer.len().saturating_add(chunk.len()) > max {
            return Err(oversized);
        }
        buffer.extend(chunk);
    }
    Ok(buffer)
}

pub async fn body<T: DeserializeOwned>(req: &mut Request) -> ApiResult<T> {
    if !req
        .headers()
        .get("Content-Type")?
        .is_some_and(|value| value.split(';').next() == Some("application/json"))
    {
        return Err(BAD);
    }
    serde_json::from_slice(&bytes(req, 48 * 1024).await?).map_err(|_| BAD)
}

pub fn stmt(db: &D1Database, sql: &str, values: Value) -> ApiResult<D1PreparedStatement> {
    let params = values
        .as_array()
        .ok_or(SERVICE)?
        .iter()
        .map(|value| match value {
            Value::String(value) => Ok(JsValue::from_str(value)),
            Value::Number(value) => Ok(JsValue::from_f64(value.as_f64().ok_or(SERVICE)?)),
            Value::Bool(value) => Ok(JsValue::from_f64(i32::from(*value).into())),
            Value::Null => Ok(JsValue::NULL),
            _ => Err(SERVICE),
        })
        .collect::<ApiResult<Vec<_>>>()?;
    Ok(db.prepare(sql).bind(&params)?)
}

pub async fn rows(db: &D1Database, sql: &str, values: Value) -> ApiResult<Vec<Value>> {
    Ok(stmt(db, sql, values)?.all().await?.results::<Value>()?)
}

pub async fn one(db: &D1Database, sql: &str, values: Value) -> ApiResult<Option<Value>> {
    Ok(stmt(db, sql, values)?.first::<Value>(None).await?)
}

pub async fn write(db: &D1Database, sql: &str, values: Value) -> ApiResult<usize> {
    Ok(stmt(db, sql, values)?
        .run()
        .await?
        .meta()?
        .and_then(|meta| meta.changes)
        .unwrap_or(0))
}

pub fn text<'a>(value: &'a Value, field: &str, min: usize, max: usize) -> ApiResult<&'a str> {
    let text = value[field].as_str().map(str::trim).ok_or(INVALID)?;
    if (min..=max).contains(&text.chars().count())
        && !text.chars().any(|c| c.is_control() && c != '\n')
    {
        Ok(text)
    } else {
        Err(INVALID)
    }
}

pub fn integer(value: &Value, field: &str, min: i64, max: i64) -> ApiResult<i64> {
    value[field]
        .as_i64()
        .filter(|v| (min..=max).contains(v))
        .ok_or(INVALID)
}

pub fn string(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

pub fn slug(name: &str) -> String {
    name.to_ascii_lowercase()
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(65)
        .collect()
}

pub fn require_id(value: &str) -> ApiResult<&str> {
    if pasar_application::valid_id(value) {
        Ok(value)
    } else {
        Err(INVALID)
    }
}

pub fn audit(
    db: &D1Database,
    village: &str,
    actor: &str,
    target: (&str, &str),
    action: &str,
    request_id: &str,
    reason: Option<&str>,
) -> ApiResult<D1PreparedStatement> {
    stmt(
        db,
        "INSERT INTO audit_logs VALUES (?,?,?,?,?,?,?,?,?)",
        json!([
            id()?,
            village,
            actor,
            action,
            target.0,
            target.1,
            request_id,
            reason,
            now()
        ]),
    )
}
