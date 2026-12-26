use laravel::http::StatusCode;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Default, Serialize)]
pub struct PaginationMeta {
    pub current_page: u64,
    pub last_page: u64,
    pub per_page: u64,
    pub total: u64,
}

/// Build a JSON success response matching PHP `responseSuccess($data, $message, $code)`.
pub fn response_success<T: Serialize>(
    data: T,
    message: impl Into<String>,
    status: StatusCode,
) -> (StatusCode, Json<Value>) {
    let serialized = serde_json::to_value(data).unwrap_or(Value::Null);

    let mut body = Map::new();
    body.insert("status".to_owned(), Value::String("success".to_owned()));
    body.insert("success".to_owned(), Value::Bool(true));
    body.insert("message".to_owned(), Value::String(message.into()));

    if let Value::Object(mut obj) = serialized {
        let is_collection_wrapper = obj.contains_key("items")
            && obj
                .keys()
                .all(|k| matches!(k.as_str(), "items" | "pagination" | "summary"));

        let items = if is_collection_wrapper {
            obj.remove("items")
        } else {
            None
        };
        let pagination = obj.remove("pagination");
        let summary = obj.remove("summary");

        body.insert(
            "resources".to_owned(),
            items.unwrap_or_else(|| Value::Object(obj)),
        );

        if let Some(p) = pagination {
            body.insert("pagination".to_owned(), p);
        }
        if let Some(s) = summary {
            body.insert("summary".to_owned(), s);
        }
    } else {
        body.insert("resources".to_owned(), serialized);
    }

    (status, Json(Value::Object(body)))
}

/// Build a JSON error response matching PHP `responseError($message, $code, ..., $data)`.
pub fn response_error(
    message: impl Into<String>,
    status: StatusCode,
    error_data: Option<Value>,
) -> (StatusCode, Json<Value>) {
    let mut body = Map::new();
    body.insert("success".to_owned(), Value::Bool(false));
    body.insert("message".to_owned(), Value::String(message.into()));

    if let Some(err) = error_data {
        body.insert("error".to_owned(), err);
    }

    (status, Json(Value::Object(body)))
}

/// Standard 404 JSON response matching PHP `bootstrap/app.php`.
pub fn response_not_found() -> (StatusCode, Json<Value>) {
    response_error("Resource not found.", StatusCode::NOT_FOUND, None)
}

/// Convenience helper for `200 OK` success responses.
pub fn ok<T: Serialize>(data: T) -> (StatusCode, Json<Value>) {
    response_success(data, "Success", StatusCode::OK)
}

/// Convenience helper for `json!({})` empty/status payloads.
pub fn ok_message(message: impl Into<String>) -> (StatusCode, Json<Value>) {
    response_success(json!({}), message, StatusCode::OK)
}

/// Convert a relative storage path into a public CDN/R2 URL (`AWS_URL`) or `/storage/...` locally.
pub fn storage_url(path: Option<&str>) -> Option<String> {
    let raw = path?.trim();
    if raw.is_empty() {
        return None;
    }
    if raw.starts_with("http://") || raw.starts_with("https://") || raw.starts_with('/') {
        return Some(raw.to_owned());
    }

    let env = laravel::config::Env::from_process();
    let app_env = env.get::<String>("APP_ENV").unwrap_or_default();
    if app_env != "testing"
        && let Some(base) = env.get::<String>("AWS_URL").filter(|s| !s.trim().is_empty())
    {
        return Some(format!("{}/{}", base.trim_end_matches('/'), raw));
    }

    Some(format!("/storage/{raw}"))
}

/// Extract numeric ID from `{slug}-{id}` or numeric `{id}` matching PHP `extractIdFromSlug`.
pub fn extract_id_from_slug(slug_url: &str) -> Option<u64> {
    if let Ok(id) = slug_url.parse::<u64>() {
        return Some(id);
    }
    let (_, tail) = slug_url.rsplit_once('-')?;
    tail.parse::<u64>().ok()
}
