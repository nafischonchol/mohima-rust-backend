use laravel::http::{HeaderValue, Next, middleware};
use laravel::prelude::*;
use ulid::Ulid;

/// Ensures every request/response carries an `X-Visitor-Id` ULID header with zero DB overhead.
#[middleware]
pub async fn handle_visitor_session(mut request: Request, next: Next) -> Response {
    let visitor_id = request
        .headers()
        .get("x-visitor-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| Ulid::generate().to_string());

    if let Ok(header_val) = HeaderValue::from_str(&visitor_id) {
        request.headers_mut().insert("x-visitor-id", header_val);
    }

    let mut response = next.run(request).await;

    if let Ok(header_val) = HeaderValue::from_str(&visitor_id) {
        response.headers_mut().insert("x-visitor-id", header_val);
    }

    response
}
