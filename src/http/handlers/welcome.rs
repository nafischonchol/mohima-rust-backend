use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::response_success;

pub async fn show() -> (StatusCode, Json<Value>) {
    response_success(
        json!({
            "service": "mohima-rust-api",
            "laravel": laravel::VERSION,
        }),
        "Success",
        StatusCode::OK,
    )
}
