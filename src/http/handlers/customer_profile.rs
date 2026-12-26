use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::auth::authenticated_actor_id;
use crate::http::responses::{response_error, response_success};
use crate::models::Client;

#[laravel::input]
#[derive(Debug)]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub gender: Option<String>,
}

async fn load_authenticated_client(
    request: &Request,
) -> Result<Client, (StatusCode, Json<Value>)> {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return Err(response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None));
    };

    Client::find(client_id)
        .await
        .ok()
        .flatten()
        .ok_or_else(|| response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None))
}

/// `GET /customer/me/profile`
pub async fn show(request: Request) -> (StatusCode, Json<Value>) {
    let client = match load_authenticated_client(&request).await {
        Ok(c) => c,
        Err(e) => return e,
    };

    response_success(
        client.to_auth_json(),
        "Profile retrieved successfully.",
        StatusCode::OK,
    )
}

/// `PUT|POST /customer/me/profile`
pub async fn update_profile(request: Request) -> (StatusCode, Json<Value>) {
    let mut client = match load_authenticated_client(&request).await {
        Ok(c) => c,
        Err(e) => return e,
    };

    let payload: UpdateProfileRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid JSON payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let mut next_name = client.name.clone();
    if let Some(name) = payload.name {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return response_error("Name cannot be empty.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
        next_name = trimmed.to_owned();
    }

    let next_email = payload.email.or_else(|| client.email.clone());
    let next_phone = payload.phone.or_else(|| client.phone.clone());
    let next_address = payload.address.or_else(|| client.address.clone());
    let next_gender = payload.gender.or_else(|| client.gender.clone());

    let updated = Client::update(&mut client)
        .name(next_name)
        .email(next_email)
        .phone(next_phone)
        .address(next_address)
        .gender(next_gender)
        .await;

    match updated {
        Ok(_) => response_success(
            client.to_auth_json(),
            "Profile updated successfully.",
            StatusCode::OK,
        ),
        Err(err) => {
            tracing::error!(?err, "failed to update profile");
            response_error(
                "Unable to update profile.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}
