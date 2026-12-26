use laravel::http::{HeaderValue, Next, middleware};
use laravel::prelude::*;

/// Adds `X-Robots-Tag: noindex, nofollow` to every API response.
#[middleware]
pub async fn no_index_api_responses(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert("x-robots-tag", HeaderValue::from_static("noindex, nofollow"));
    response
}
