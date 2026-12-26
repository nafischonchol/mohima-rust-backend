use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::auth::authenticated_actor_id;
use crate::http::responses::{response_error, response_not_found, response_success};
use crate::models::ClientAddress;

#[laravel::input]
#[derive(Debug)]
pub struct AddressRequest {
    pub name: String,
    pub phone: String,
    pub address: String,
    pub city: String,
    pub label: Option<String>,
    pub is_default: Option<bool>,
}

fn require_client_id(request: &Request) -> Result<u64, (StatusCode, Json<Value>)> {
    authenticated_actor_id(request.headers())
        .ok_or_else(|| response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None))
}

async fn find_owned_address(client_id: u64, address_id: u64) -> Option<ClientAddress> {
    ClientAddress::query()
        .filter(col("id").eq(address_id))
        .filter(col("client_id").eq(client_id))
        .first()
        .await
        .ok()
        .flatten()
}

/// `GET /customer/me/addresses`
pub async fn index(request: Request) -> (StatusCode, Json<Value>) {
    let client_id = match require_client_id(&request) {
        Ok(id) => id,
        Err(e) => return e,
    };

    match ClientAddress::query()
        .filter(col("client_id").eq(client_id))
        .order_by("id")
        .get()
        .await
    {
        Ok(mut addresses) => {
            addresses.sort_by(|a, b| b.is_default.cmp(&a.is_default).then(b.id.cmp(&a.id)));
            response_success(
                addresses,
                "Addresses retrieved successfully.",
                StatusCode::OK,
            )
        }
        Err(err) => {
            tracing::error!(?err, "failed to fetch addresses");
            response_error(
                "Unable to fetch addresses.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `POST /customer/me/addresses`
pub async fn store(request: Request) -> (StatusCode, Json<Value>) {
    let client_id = match require_client_id(&request) {
        Ok(id) => id,
        Err(e) => return e,
    };

    let payload: AddressRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error(
                "Invalid address payload.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }
    };

    let is_default = payload.is_default.unwrap_or(false);
    if is_default {
        let _ = ClientAddress::query()
            .filter(col("client_id").eq(client_id))
            .update()
            .is_default(false)
            .await;
    }

    match ClientAddress::create()
        .client_id(client_id)
        .name(payload.name.trim().to_owned())
        .phone(payload.phone.trim().to_owned())
        .address(payload.address.trim().to_owned())
        .city(payload.city.trim().to_owned())
        .label(payload.label.unwrap_or_else(|| "HOME".to_owned()))
        .is_default(is_default)
        .await
    {
        Ok(created) => {
            response_success(created, "Address created successfully.", StatusCode::CREATED)
        }
        Err(err) => {
            tracing::error!(?err, "failed to create address");
            response_error(
                "Unable to create address.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `PUT /customer/me/addresses/{id}`
pub async fn update(
    Params(id): Params<u64>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    let client_id = match require_client_id(&request) {
        Ok(id) => id,
        Err(e) => return e,
    };

    let Some(mut existing) = find_owned_address(client_id, id).await else {
        return response_not_found();
    };

    let payload: AddressRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error(
                "Invalid address payload.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }
    };

    let is_default = payload.is_default.unwrap_or(existing.is_default);
    if is_default && !existing.is_default {
        let _ = ClientAddress::query()
            .filter(col("client_id").eq(client_id))
            .update()
            .is_default(false)
            .await;
    }

    let next_label = payload.label.unwrap_or_else(|| existing.label.clone());
    match ClientAddress::update(&mut existing)
        .name(payload.name.trim().to_owned())
        .phone(payload.phone.trim().to_owned())
        .address(payload.address.trim().to_owned())
        .city(payload.city.trim().to_owned())
        .label(next_label)
        .is_default(is_default)
        .await
    {
        Ok(_) => {
            response_success(existing, "Address updated successfully.", StatusCode::OK)
        }
        Err(err) => {
            tracing::error!(?err, "failed to update address");
            response_error(
                "Unable to update address.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `DELETE /customer/me/addresses/{id}`
pub async fn destroy(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let client_id = match require_client_id(&request) {
        Ok(id) => id,
        Err(e) => return e,
    };

    let Some(existing) = find_owned_address(client_id, id).await else {
        return response_not_found();
    };

    match ClientAddress::delete(existing).await {
        Ok(_) => response_success(json!({}), "Address deleted successfully.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to delete address");
            response_error(
                "Unable to delete address.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `PUT /customer/me/addresses/{id}/set-default`
pub async fn set_default(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let client_id = match require_client_id(&request) {
        Ok(id) => id,
        Err(e) => return e,
    };

    let Some(mut existing) = find_owned_address(client_id, id).await else {
        return response_not_found();
    };

    let _ = ClientAddress::query()
        .filter(col("client_id").eq(client_id))
        .update()
        .is_default(false)
        .await;

    match ClientAddress::update(&mut existing).is_default(true).await {
        Ok(_) => response_success(existing, "Default address updated.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to set default address");
            response_error(
                "Unable to set default address.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}
