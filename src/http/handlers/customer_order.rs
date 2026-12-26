use std::collections::HashMap;

use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};
use ulid::Ulid;

use crate::http::auth::authenticated_actor_id;
use crate::http::handlers::customer_cart::{load_owner_cart_items, resolve_cart_owner};
use crate::http::responses::{
    PaginationMeta, ok, response_error, response_not_found, response_success,
};
use crate::models::{Cart, Order, OrderItem, Product, ProductVariant};

#[laravel::input]
#[derive(Debug)]
pub struct OrderItemInput {
    pub product_variant_id: u64,
    pub quantity: i32,
}

#[laravel::input]
#[derive(Debug)]
pub struct PlaceOrderRequest {
    pub name: String,
    pub phone: String,
    pub address: String,
    pub city: Option<String>,
    pub delivery_charge: Option<f64>,
    pub discount_amount: Option<f64>,
    pub items: Option<Vec<OrderItemInput>>,
}

#[laravel::query]
#[derive(Debug, Default)]
pub struct OrderListQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

fn effective_price(v: &ProductVariant) -> f64 {
    match v.discount_price {
        Some(d) if d > 0.0 && d < v.price => d,
        _ => v.price,
    }
}

/// `POST /customer/orders` — guest or authenticated checkout with server-side price & stock checks.
pub async fn store(request: Request) -> (StatusCode, Json<Value>) {
    let owner = resolve_cart_owner(request.headers()).await;
    let payload: PlaceOrderRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error(
                "Invalid order payload.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }
    };

    if payload.name.trim().is_empty()
        || payload.phone.trim().is_empty()
        || payload.address.trim().is_empty()
    {
        return response_error(
            "Name, phone, and address are required.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let cart_items = load_owner_cart_items(&owner).await.unwrap_or_default();
    let requested_lines: Vec<(u64, i32)> = match &payload.items {
        Some(explicit) if !explicit.is_empty() => explicit
            .iter()
            .map(|i| (i.product_variant_id, i.quantity))
            .collect(),
        _ => cart_items
            .iter()
            .map(|c| (c.product_variant_id, c.quantity))
            .collect(),
    };

    if requested_lines.is_empty() {
        return response_error(
            "Your cart is empty.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let mut resolved_lines = Vec::with_capacity(requested_lines.len());
    let mut total_amount = 0.0_f64;

    for (variant_id, qty) in requested_lines {
        if qty < 1 {
            return response_error(
                "Item quantity must be at least 1.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }

        let Some(variant) = ProductVariant::find(variant_id).await.ok().flatten() else {
            return response_error(
                "One or more selected products are unavailable.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        };

        if !variant.is_active || variant.stock < qty {
            return response_error(
                "Insufficient stock for one or more items.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }

        let product = Product::find(variant.product_id).await.ok().flatten();
        let unit_price = effective_price(&variant);
        let line_total = unit_price * f64::from(qty);
        total_amount += line_total;

        resolved_lines.push((variant, product, qty, unit_price, line_total));
    }

    let delivery_charge = payload.delivery_charge.unwrap_or(0.0).max(0.0);
    let discount_amount = payload
        .discount_amount
        .unwrap_or(0.0)
        .clamp(0.0, total_amount);
    let grand_total = (total_amount - discount_amount + delivery_charge).max(0.0);
    let invoice_no = format!("INV-{}", Ulid::generate());

    let client_snapshot = json!({
        "name": payload.name.trim(),
        "phone": payload.phone.trim(),
        "address": payload.address.trim(),
        "city": payload.city,
    });

    let order = match Order::create()
        .invoice_no(invoice_no)
        .client_id(owner.client_id)
        .client_snapshot(Some(client_snapshot))
        .total_amount(total_amount)
        .discount_amount(discount_amount)
        .grand_total(grand_total)
        .tax_amount(0.0)
        .delivery_charge(Some(delivery_charge))
        .paid_amount(0.0)
        .change_amount(0.0)
        .status("placed".to_owned())
        .parcel_booking_status(Some("none".to_owned()))
        .await
    {
        Ok(o) => o,
        Err(err) => {
            tracing::error!(?err, "failed to create order");
            return response_error(
                "Unable to place order.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            );
        }
    };

    let mut created_items = Vec::with_capacity(resolved_lines.len());
    for (mut variant, product, qty, unit_price, line_total) in resolved_lines {
        let next_stock = variant.stock - qty;
        let _ = ProductVariant::update(&mut variant).stock(next_stock).await;

        let snapshot = json!({
            "name": product.as_ref().map(|p| p.name.as_str()).unwrap_or("Product"),
            "sku": variant.sku,
        });

        if let Ok(item) = OrderItem::create()
            .order_id(order.id)
            .product_id(Some(variant.product_id))
            .product_variant_id(Some(variant.id))
            .product_snapshot(Some(snapshot))
            .unit_price(unit_price)
            .quantity(qty)
            .total(line_total)
            .await
        {
            created_items.push(item);
        }
    }

    if payload.items.is_none() {
        for c in cart_items {
            let _ = Cart::delete(c).await;
        }
    }

    let mut order_json = serde_json::to_value(&order).unwrap_or(Value::Null);
    if let Value::Object(ref mut map) = order_json {
        map.insert("items".to_owned(), json!(created_items));
    }

    response_success(
        order_json,
        "Order placed successfully.",
        StatusCode::CREATED,
    )
}

/// `GET /customer/me/orders`
pub async fn index(request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let qp: OrderListQuery = request.query().await.unwrap_or_default();
    let per_page = qp.per_page.unwrap_or(10).clamp(1, 50);
    let page = qp.page.unwrap_or(1);

    let mut orders = match Order::query()
        .filter(col("client_id").eq(client_id))
        .order_by("id")
        .get()
        .await
    {
        Ok(rows) => rows,
        Err(err) => {
            tracing::error!(?err, "failed to load orders");
            return response_error("Unable to fetch orders.", StatusCode::INTERNAL_SERVER_ERROR, None);
        }
    };
    orders.reverse();

    let total = orders.len() as u64;
    let last_page = std::cmp::max(1, total.div_ceil(per_page));
    let current_page = page.clamp(1, last_page);
    let offset = ((current_page - 1) * per_page) as usize;
    let page_orders: Vec<Order> = orders
        .into_iter()
        .skip(offset)
        .take(per_page as usize)
        .collect();

    let all_items = OrderItem::query().get().await.unwrap_or_default();
    let mut items_by_order: HashMap<u64, Vec<&OrderItem>> = HashMap::new();
    for item in &all_items {
        items_by_order.entry(item.order_id).or_default().push(item);
    }

    let payload: Vec<Value> = page_orders
        .into_iter()
        .map(|o| {
            let order_items = items_by_order
                .get(&o.id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let mut val = serde_json::to_value(&o).unwrap_or(Value::Null);
            if let Value::Object(ref mut map) = val {
                map.insert("items".to_owned(), json!(order_items));
            }
            val
        })
        .collect();

    response_success(
        json!({
            "items": payload,
            "pagination": PaginationMeta {
                current_page,
                last_page,
                per_page,
                total,
            }
        }),
        "Orders retrieved successfully.",
        StatusCode::OK,
    )
}

/// `GET /customer/me/orders/{id}`
pub async fn show(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(client_id) = authenticated_actor_id(request.headers()) else {
        return response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None);
    };

    let Some(order) = Order::query()
        .filter(col("id").eq(id))
        .filter(col("client_id").eq(client_id))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return response_not_found();
    };

    let items = OrderItem::query()
        .filter(col("order_id").eq(order.id))
        .get()
        .await
        .unwrap_or_default();

    let mut val = serde_json::to_value(&order).unwrap_or(Value::Null);
    if let Value::Object(ref mut map) = val {
        map.insert("items".to_owned(), json!(items));
    }

    ok(val)
}
