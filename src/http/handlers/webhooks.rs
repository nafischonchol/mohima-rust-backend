use std::collections::HashMap;

use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::auth::constant_time_eq;

fn parse_query_params(raw_query: Option<&str>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(q) = raw_query else {
        return map;
    };

    for pair in q.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(k.to_owned(), v.to_owned());
        }
    }
    map
}

/// Shared DRY Meta webhook challenge verifier for Facebook Messenger & WhatsApp.
async fn verify_meta_challenge(request: Request, env_token_key: &str) -> (StatusCode, String) {
    let qp = parse_query_params(request.uri().query());
    let mode = qp
        .get("hub_mode")
        .or_else(|| qp.get("hub.mode"))
        .map(String::as_str);
    let token = qp
        .get("hub_verify_token")
        .or_else(|| qp.get("hub.verify_token"))
        .map(String::as_str)
        .unwrap_or("");
    let challenge = qp
        .get("hub_challenge")
        .or_else(|| qp.get("hub.challenge"))
        .cloned()
        .unwrap_or_default();

    let env = laravel::config::Env::from_process();
    let expected = env.get::<String>(env_token_key).unwrap_or_default();
    let app_env = env
        .get::<String>("APP_ENV")
        .unwrap_or_else(|| "local".to_owned());
    let is_local_or_testing = matches!(app_env.as_str(), "local" | "testing");

    let token_matches = if expected.is_empty() {
        is_local_or_testing
    } else {
        constant_time_eq(token, &expected)
    };

    if mode == Some("subscribe") && token_matches {
        (StatusCode::OK, challenge)
    } else {
        (StatusCode::FORBIDDEN, "Forbidden".to_owned())
    }
}

async fn handle_meta_event(request: Request, channel: &str) -> (StatusCode, String) {
    let payload: Value = match request.json() {
        Ok(v) => v,
        Err(_) => return (StatusCode::BAD_REQUEST, "Invalid JSON".to_owned()),
    };

    let entries = payload
        .get("entry")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    tracing::info!(channel, entries, "received Meta webhook payload");

    (StatusCode::OK, "EVENT_RECEIVED".to_owned())
}

/// `GET /webhooks/facebook`
pub async fn verify_facebook(request: Request) -> (StatusCode, String) {
    verify_meta_challenge(request, "FACEBOOK_VERIFY_TOKEN").await
}

/// `POST /webhooks/facebook`
pub async fn handle_facebook(request: Request) -> (StatusCode, String) {
    handle_meta_event(request, "facebook").await
}

/// `GET /webhooks/whatsapp`
pub async fn verify_whatsapp(request: Request) -> (StatusCode, String) {
    verify_meta_challenge(request, "WHATSAPP_VERIFY_TOKEN").await
}

/// `POST /webhooks/whatsapp`
pub async fn handle_whatsapp(request: Request) -> (StatusCode, String) {
    handle_meta_event(request, "whatsapp").await
}
