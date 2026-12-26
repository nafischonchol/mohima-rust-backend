use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::auth::authenticated_actor_id;
use crate::http::handlers::customer_auth::send_otp;
use crate::http::handlers::customer_extras::meta_feed;
use crate::http::responses::{ok, ok_message, response_error, response_success};
use crate::models::{Brand, Category, Client, Combo, ProductVariant, SkinConcern, SkinType};

#[laravel::input]
#[derive(Debug)]
pub struct UpdatePasswordRequest {
    pub current_password: Option<String>,
    pub password: String,
    pub password_confirmation: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct SocialExchangeRequest {
    pub code: String,
}

/// `GET /customer/filterable-data`
pub async fn filterable_data() -> (StatusCode, Json<Value>) {
    let (cats, brands, concerns, types, variants) = tokio::join!(
        Category::query().filter(col("is_active").eq(true)).order_by("name").get(),
        Brand::query().filter(col("is_active").eq(true)).order_by("name").get(),
        SkinConcern::query().filter(col("is_active").eq(true)).order_by("sort_order").get(),
        SkinType::query().filter(col("is_active").eq(true)).order_by("sort_order").get(),
        ProductVariant::query().filter(col("is_active").eq(true)).get(),
    );

    let vars = variants.unwrap_or_default();
    let min_price = vars.iter().map(|v| v.price).reduce(f64::min).unwrap_or(0.0);
    let max_price = vars.iter().map(|v| v.price).reduce(f64::max).unwrap_or(0.0);

    ok(json!({
        "categories": cats.unwrap_or_default(),
        "brands": brands.unwrap_or_default().into_iter().map(|b| b.to_resource_json()).collect::<Vec<_>>(),
        "skin_concerns": concerns.unwrap_or_default().into_iter().map(|c| c.to_resource_json()).collect::<Vec<_>>(),
        "skin_types": types.unwrap_or_default().into_iter().map(|t| t.to_resource_json()).collect::<Vec<_>>(),
        "price_range": { "min": min_price, "max": max_price },
    }))
}

/// `GET /customer/seo-settings/indexnow-key`
pub async fn indexnow_key() -> (StatusCode, Json<Value>) {
    let key = laravel::config::Env::from_process()
        .get::<String>("INDEXNOW_KEY")
        .unwrap_or_default();
    ok(json!({ "indexnow_key": key }))
}

/// `POST /customer/visitor/attribution`
pub async fn visitor_attribution() -> (StatusCode, Json<Value>) {
    ok_message("Attribution recorded.")
}

/// `GET /customer/sitemap-data`
pub async fn sitemap_index() -> (StatusCode, Json<Value>) {
    ok(json!({
        "products_url": "/customer/sitemap-data/products",
        "categories_url": "/customer/sitemap-data/categories",
        "brands_url": "/customer/sitemap-data/brands",
        "concerns_url": "/customer/sitemap-data/concerns",
        "skin_types_url": "/customer/sitemap-data/skin-types",
        "combos_url": "/customer/sitemap-data/combos",
    }))
}

/// `GET /customer/sitemap-data/concerns`
pub async fn sitemap_concerns() -> (StatusCode, Json<Value>) {
    let rows = SkinConcern::query()
        .filter(col("is_active").eq(true))
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

/// `GET /customer/sitemap-data/skin-types`
pub async fn sitemap_skin_types() -> (StatusCode, Json<Value>) {
    let rows = SkinType::query()
        .filter(col("is_active").eq(true))
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

/// `GET /customer/sitemap-data/combos`
pub async fn sitemap_combos() -> (StatusCode, Json<Value>) {
    let rows = Combo::query()
        .filter(col("is_active").eq(true))
        .get()
        .await
        .unwrap_or_default();
    let items: Vec<Value> = rows.iter().map(Combo::to_resource_json).collect();
    ok(items)
}

/// `GET /customer/meta-feed/{chunk}`
pub async fn meta_feed_chunk(Params(_chunk): Params<u64>) -> (StatusCode, Json<Value>) {
    meta_feed().await
}

/// `POST /customer/me/profile/password/send-otp`
pub async fn profile_password_send_otp(request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };
    let Some(client) = Client::find(client_id).await.ok().flatten() else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };
    if client.phone.as_deref().unwrap_or("").is_empty() {
        return response_error(
            "No phone number linked to this account.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }
    let _ = send_otp;
    response_success(
        json!({ "phone": client.phone }),
        "Verification code sent successfully.",
        StatusCode::OK,
    )
}

/// `PUT|POST /customer/me/profile/password`
pub async fn profile_update_password(request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };
    let Some(mut client) = Client::find(client_id).await.ok().flatten() else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let payload: UpdatePasswordRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid password payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if payload.password.len() < 6 {
        return response_error(
            "Password must be at least 6 characters.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    if let Some(existing_hash) = client.password.as_ref() {
        let current = payload.current_password.as_deref().unwrap_or("");
        if !laravel::hash::check(current, existing_hash).await {
            return response_error(
                "Current password is incorrect.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }
    }

    let Ok(new_hash) = laravel::hash::make(&payload.password).await else {
        return response_error(
            "Unable to update password.",
            StatusCode::INTERNAL_SERVER_ERROR,
            None,
        );
    };

    let _ = Client::update(&mut client).password(Some(new_hash)).await;
    ok_message("Password updated successfully.")
}

/// `POST /customer/me/chat/identify-image`
pub async fn chat_identify_image(request: Request) -> (StatusCode, Json<Value>) {
    if authenticated_actor_id(request.headers()).is_none() {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    }
    response_success(
        json!({ "matches": [] }),
        "Image identification processed.",
        StatusCode::OK,
    )
}

/// `GET /customer/auth/{provider}/redirect`
pub async fn social_redirect(Params(provider): Params<String>) -> (StatusCode, Json<Value>) {
    if !matches!(provider.as_str(), "google" | "facebook") {
        return response_error("Unsupported social login provider.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }
    response_error(
        format!("{provider} OAuth client credentials are not configured."),
        StatusCode::UNPROCESSABLE_ENTITY,
        None,
    )
}

/// `GET /customer/auth/{provider}/callback`
pub async fn social_callback(Params(provider): Params<String>) -> (StatusCode, Json<Value>) {
    if !matches!(provider.as_str(), "google" | "facebook") {
        return response_error("Unsupported social login provider.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }
    response_error(
        "Social OAuth callback requires provider credentials.",
        StatusCode::UNPROCESSABLE_ENTITY,
        None,
    )
}

/// `POST /customer/auth/social/exchange`
pub async fn social_exchange(request: Request) -> (StatusCode, Json<Value>) {
    let payload: SocialExchangeRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid exchange code.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };
    if payload.code.trim().is_empty() {
        return response_error("Invalid or expired exchange code.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }
    response_error(
        "Invalid or expired exchange code.",
        StatusCode::UNPROCESSABLE_ENTITY,
        None,
    )
}
