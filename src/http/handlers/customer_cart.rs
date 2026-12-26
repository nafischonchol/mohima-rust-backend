use std::collections::HashMap;

use laravel::db::col;
use laravel::http::{HeaderMap, StatusCode};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::auth::{TokenActor, authenticate_bearer_token};
use crate::http::responses::{
    ok_message, response_error, response_not_found, response_success, storage_url,
};
use crate::models::{Cart, Product, ProductVariant};

#[laravel::input]
#[derive(Debug)]
pub struct AddToCartRequest {
    pub product_variant_id: u64,
    pub quantity: Option<i32>,
}

#[laravel::input]
#[derive(Debug)]
pub struct UpdateCartRequest {
    pub quantity: i32,
}

#[derive(Debug, Clone)]
pub struct CartOwner {
    pub client_id: Option<u64>,
    pub visitor_id: String,
}

/// Resolve optional client auth + visitor ID for guest/authenticated cart parity.
pub async fn resolve_cart_owner(headers: &HeaderMap) -> CartOwner {
    let client_id = match authenticate_bearer_token(headers).await {
        Ok(auth) if auth.actor == TokenActor::Client => Some(auth.tokenable_id),
        _ => None,
    };

    let visitor_id = headers
        .get("x-visitor-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("guest")
        .to_owned();

    CartOwner {
        client_id,
        visitor_id,
    }
}

pub async fn load_owner_cart_items(owner: &CartOwner) -> laravel::Result<Vec<Cart>> {
    if let Some(cid) = owner.client_id {
        Cart::query()
            .filter(col("client_id").eq(cid))
            .order_by("id")
            .get()
            .await
    } else {
        Cart::query()
            .filter(col("visitor_id").eq(owner.visitor_id.as_str()))
            .order_by("id")
            .get()
            .await
    }
}

fn effective_variant_price(v: &ProductVariant) -> f64 {
    match v.discount_price {
        Some(d) if d > 0.0 && d < v.price => d,
        _ => v.price,
    }
}

async fn hydrate_cart_payload(items: &[Cart]) -> laravel::Result<Value> {
    if items.is_empty() {
        return Ok(json!({
            "items": [],
            "summary": {
                "subtotal": 0.0,
                "total_items": 0,
            }
        }));
    }

    let (products, variants) = tokio::try_join!(
        Product::query().get(),
        ProductVariant::query().get(),
    )?;

    let products_by_id: HashMap<u64, &Product> = products.iter().map(|p| (p.id, p)).collect();
    let variants_by_id: HashMap<u64, &ProductVariant> =
        variants.iter().map(|v| (v.id, v)).collect();

    let mut subtotal = 0.0_f64;
    let mut total_items = 0_i64;
    let mut hydrated = Vec::with_capacity(items.len());

    for item in items {
        let Some(variant) = variants_by_id.get(&item.product_variant_id).copied() else {
            continue;
        };
        let Some(product) = products_by_id.get(&item.product_id).copied() else {
            continue;
        };

        let unit_price = effective_variant_price(variant);
        let line_total = unit_price * f64::from(item.quantity);
        subtotal += line_total;
        total_items += i64::from(item.quantity);

        hydrated.push(json!({
            "id": item.id,
            "product_id": item.product_id,
            "product_variant_id": item.product_variant_id,
            "quantity": item.quantity,
            "unit_price": unit_price,
            "line_total": line_total,
            "product": {
                "id": product.id,
                "name": product.name,
                "slug": product.slug,
                "slug_url": product.slug_url(),
                "thumbnail": storage_url(product.image.as_deref()),
            },
            "variant": variant.to_resource_json(),
        }));
    }

    Ok(json!({
        "items": hydrated,
        "summary": {
            "subtotal": subtotal,
            "total_items": total_items,
        }
    }))
}

fn owns_cart_item(owner: &CartOwner, item: &Cart) -> bool {
    match owner.client_id {
        Some(cid) => item.client_id == Some(cid),
        None => item.client_id.is_none() && item.visitor_id == owner.visitor_id,
    }
}

/// `GET /customer/cart`
pub async fn index(request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;

    match load_owner_cart_items(&owner).await {
        Ok(items) => match hydrate_cart_payload(&items).await {
            Ok(payload) => response_success(payload, "Success", StatusCode::OK),
            Err(err) => {
                tracing::error!(?err, "failed to hydrate cart");
                response_error("Unable to load cart.", StatusCode::INTERNAL_SERVER_ERROR, None)
            }
        },
        Err(err) => {
            tracing::error!(?err, "failed to fetch cart");
            response_error("Unable to fetch cart.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `POST /customer/cart`
pub async fn store(request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;
    let payload: AddToCartRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid cart payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let qty = payload.quantity.unwrap_or(1);
    if qty < 1 {
        return response_error(
            "Quantity must be at least 1.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let Some(variant) = ProductVariant::find(payload.product_variant_id)
        .await
        .ok()
        .flatten()
    else {
        return response_not_found();
    };

    if !variant.is_active {
        return response_error("Product variant is unavailable.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let existing_items = load_owner_cart_items(&owner).await.unwrap_or_default();
    if let Some(mut existing) = existing_items
        .into_iter()
        .find(|i| i.product_variant_id == variant.id)
    {
        let new_qty = existing.quantity + qty;
        if new_qty > variant.stock {
            return response_error(
                "Requested quantity exceeds available stock.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }

        match Cart::update(&mut existing).quantity(new_qty).await {
            Ok(_) => response_success(existing, "Cart updated successfully.", StatusCode::OK),
            Err(err) => {
                tracing::error!(?err, "failed to update cart item");
                response_error("Unable to update cart.", StatusCode::INTERNAL_SERVER_ERROR, None)
            }
        }
    } else {
        if qty > variant.stock {
            return response_error(
                "Requested quantity exceeds available stock.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }

        match Cart::create()
            .visitor_id(owner.visitor_id)
            .client_id(owner.client_id)
            .product_id(variant.product_id)
            .product_variant_id(variant.id)
            .quantity(qty)
            .await
        {
            Ok(created) => {
                response_success(created, "Item added to cart.", StatusCode::CREATED)
            }
            Err(err) => {
                tracing::error!(?err, "failed to add cart item");
                response_error("Unable to add item to cart.", StatusCode::INTERNAL_SERVER_ERROR, None)
            }
        }
    }
}

/// `PUT /customer/cart/{id}`
pub async fn update(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;
    let payload: UpdateCartRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid cart payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if payload.quantity < 1 {
        return response_error(
            "Quantity must be at least 1.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let Some(mut item) = Cart::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    if !owns_cart_item(&owner, &item) {
        return response_not_found();
    }

    let Some(variant) = ProductVariant::find(item.product_variant_id)
        .await
        .ok()
        .flatten()
    else {
        return response_not_found();
    };

    if payload.quantity > variant.stock {
        return response_error(
            "Requested quantity exceeds available stock.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    match Cart::update(&mut item).quantity(payload.quantity).await {
        Ok(_) => response_success(item, "Cart updated successfully.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to update cart");
            response_error("Unable to update cart.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `DELETE /customer/cart/{id}`
pub async fn destroy(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;
    let Some(item) = Cart::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    if !owns_cart_item(&owner, &item) {
        return response_not_found();
    }

    match Cart::delete(item).await {
        Ok(_) => ok_message("Item removed from cart."),
        Err(err) => {
            tracing::error!(?err, "failed to delete cart item");
            response_error("Unable to remove item.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `DELETE /customer/cart`
pub async fn clear(request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;
    let items = load_owner_cart_items(&owner).await.unwrap_or_default();

    for item in items {
        let _ = Cart::delete(item).await;
    }

    ok_message("Cart cleared successfully.")
}
