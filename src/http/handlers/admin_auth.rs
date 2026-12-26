use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::auth::{TokenActor, authenticated_actor_id, issue_sanctum_token};
use crate::http::responses::{response_error, response_success};
use crate::models::Admin;

#[laravel::input]
#[derive(Debug)]
pub struct AdminLoginRequest {
    pub email: String,
    pub password: String,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminProfileUpdateRequest {
    pub name: Option<String>,
    pub phone: Option<String>,
}

/// `POST /admin/login` — matches PHP `Admin\AuthController::login`.
pub async fn login(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminLoginRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid credentials", StatusCode::UNAUTHORIZED, None);
        }
    };

    let email = payload.email.trim();
    if email.is_empty() || payload.password.is_empty() {
        return response_error("Invalid credentials", StatusCode::UNAUTHORIZED, None);
    }

    let Some(admin) = Admin::query()
        .filter(col("email").eq(email))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return response_error("Invalid credentials", StatusCode::UNAUTHORIZED, None);
    };

    if !laravel::hash::check(&payload.password, &admin.password).await {
        return response_error("Invalid credentials", StatusCode::UNAUTHORIZED, None);
    }

    if !admin.is_active {
        return response_error("Account is inactive", StatusCode::FORBIDDEN, None);
    }

    let token = match issue_sanctum_token(TokenActor::Admin, admin.id, "admin_token").await {
        Ok(t) => t,
        Err(err) => {
            tracing::error!(?err, "failed to issue admin token");
            return response_error(
                "Unable to issue authentication token.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            );
        }
    };

    response_success(
        json!({
            "admin": admin,
            "token": token,
        }),
        "Login successful",
        StatusCode::OK,
    )
}

/// `GET /admin/profile`
pub async fn profile(request: Request) -> (StatusCode, Json<Value>) {
    let Some(admin_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    match Admin::find(admin_id).await {
        Ok(Some(admin)) => response_success(admin, "Success", StatusCode::OK),
        _ => response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None),
    }
}

/// `POST /admin/profile`
pub async fn update_profile(request: Request) -> (StatusCode, Json<Value>) {
    let Some(admin_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let Some(mut admin) = Admin::find(admin_id).await.ok().flatten() else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let payload: AdminProfileUpdateRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid JSON payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let next_name = payload
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| admin.name.clone());
    let next_phone = payload.phone.or_else(|| admin.phone.clone());

    match Admin::update(&mut admin)
        .name(next_name)
        .phone(next_phone)
        .await
    {
        Ok(_) => response_success(admin, "Profile updated successfully.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to update admin profile");
            response_error(
                "Unable to update profile.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}
