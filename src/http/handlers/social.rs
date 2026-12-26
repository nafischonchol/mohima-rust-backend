use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::{response_error, response_success};

#[laravel::query]
#[derive(Debug, Default)]
pub struct SocialCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

async fn handle_social_callback(
    provider: &str,
    request: Request,
) -> (StatusCode, Json<Value>) {
    let qp: SocialCallbackQuery = request.query().await.unwrap_or_default();
    if let Some(err) = qp.error {
        return response_error(
            format!("{provider} OAuth cancelled or denied: {err}"),
            StatusCode::BAD_REQUEST,
            None,
        );
    }

    let Some(state) = qp.state.filter(|s| !s.trim().is_empty()) else {
        return response_error("Missing OAuth state.", StatusCode::BAD_REQUEST, None);
    };

    response_success(
        json!({
            "provider": provider,
            "state": state,
            "has_code": qp.code.is_some(),
        }),
        format!("{provider} callback received."),
        StatusCode::OK,
    )
}

/// `GET /social/tiktok/callback`
pub async fn tiktok_callback(request: Request) -> (StatusCode, Json<Value>) {
    handle_social_callback("tiktok", request).await
}

/// `GET /social/youtube/callback`
pub async fn youtube_callback(request: Request) -> (StatusCode, Json<Value>) {
    handle_social_callback("youtube", request).await
}
