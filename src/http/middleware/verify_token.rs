use laravel::http::{HeaderValue, Next, middleware};
use laravel::prelude::*;

use crate::http::auth::{TokenActor, authenticate_bearer_token};
use crate::http::responses::response_error;
use crate::models::{Admin, Client};

/// Shared DRY token verification helper for both Admin and Client routes.
async fn verify_actor_token(
    mut request: Request,
    next: Next,
    required_actor: TokenActor,
) -> Response {
    // Strip any client-supplied internal auth headers to prevent spoofing.
    request.headers_mut().remove("x-auth-actor-id");
    request.headers_mut().remove("x-auth-actor-type");

    let auth = match authenticate_bearer_token(request.headers()).await {
        Ok(auth) => auth,
        Err(err_resp) => return err_resp.into_response(),
    };

    if auth.actor != required_actor {
        return response_error(
            required_actor.unauthorized_message(),
            laravel::http::StatusCode::FORBIDDEN,
            None,
        )
        .into_response();
    }

    let is_active = match required_actor {
        TokenActor::Admin => Admin::find(auth.tokenable_id)
            .await
            .ok()
            .flatten()
            .map(|a| a.is_active),
        TokenActor::Client => Client::find(auth.tokenable_id)
            .await
            .ok()
            .flatten()
            .map(|c| c.is_active),
    };

    match is_active {
        Some(true) => {}
        Some(false) => {
            return response_error(
                required_actor.inactive_message(),
                laravel::http::StatusCode::FORBIDDEN,
                None,
            )
            .into_response();
        }
        None => {
            return response_error(
                "Unauthenticated.",
                laravel::http::StatusCode::UNAUTHORIZED,
                None,
            )
            .into_response();
        }
    }

    if let Ok(val) = HeaderValue::from_str(&auth.tokenable_id.to_string()) {
        request.headers_mut().insert("x-auth-actor-id", val);
    }
    if let Ok(val) = HeaderValue::from_str(auth.actor.tokenable_type()) {
        request.headers_mut().insert("x-auth-actor-type", val);
    }

    next.run(request).await
}

/// Middleware equivalent to PHP `admin.check` (`VerifyAdminToken`).
#[middleware]
pub async fn verify_admin_token(request: Request, next: Next) -> Response {
    verify_actor_token(request, next, TokenActor::Admin).await
}

/// Middleware equivalent to PHP `client.check` (`VerifyClientToken`).
#[middleware]
pub async fn verify_client_token(request: Request, next: Next) -> Response {
    verify_actor_token(request, next, TokenActor::Client).await
}
