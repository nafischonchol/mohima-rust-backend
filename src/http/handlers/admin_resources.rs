use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::{
    PaginationMeta, ok, response_error, response_not_found, response_success,
};
use crate::models::{Brand, Category, Client, Order, OrderItem, Product};

#[laravel::query]
#[derive(Debug, Default)]
pub struct AdminListQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub status: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct UpdateOrderStatusRequest {
    pub status: String,
}

#[laravel::input]
#[derive(Debug)]
pub struct CreateBrandRequest {
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct CreateCategoryRequest {
    pub name: String,
    pub slug: String,
    pub parent_id: Option<u64>,
    pub is_active: Option<bool>,
    pub is_header_menu: Option<bool>,
}

fn paginate_slice<T: Clone>(items: Vec<T>, page: u64, per_page: u64) -> (Vec<T>, PaginationMeta) {
    let total = items.len() as u64;
    let per_page = per_page.clamp(1, 100);
    let last_page = std::cmp::max(1, total.div_ceil(per_page));
    let current_page = page.clamp(1, last_page);
    let offset = ((current_page - 1) * per_page) as usize;
    let slice = items
        .into_iter()
        .skip(offset)
        .take(per_page as usize)
        .collect();

    (
        slice,
        PaginationMeta {
            current_page,
            last_page,
            per_page,
            total,
        },
    )
}

/// `GET /admin/dashboard`
pub async fn dashboard() -> (StatusCode, Json<Value>) {
    let (orders, products, clients, brands, categories) = match tokio::try_join!(
        Order::query().get(),
        Product::query().get(),
        Client::query().get(),
        Brand::query().get(),
        Category::query().get(),
    ) {
        Ok(res) => res,
        Err(err) => {
            tracing::error!(?err, "failed to load dashboard summary");
            return response_error(
                "Unable to load dashboard summary.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            );
        }
    };

    let total_revenue: f64 = orders
        .iter()
        .filter(|o| o.status != "cancelled")
        .map(|o| o.grand_total)
        .sum();
    let pending_orders = orders.iter().filter(|o| o.status == "placed").count();

    ok(json!({
        "total_orders": orders.len(),
        "pending_orders": pending_orders,
        "total_revenue": total_revenue,
        "total_products": products.len(),
        "total_clients": clients.len(),
        "total_brands": brands.len(),
        "total_categories": categories.len(),
    }))
}

/// `GET /admin/orders`
pub async fn orders_index(request: Request) -> (StatusCode, Json<Value>) {
    let qp: AdminListQuery = request.query().await.unwrap_or_default();
    let mut query = Order::query().order_by("id");
    if let Some(st) = qp.status.as_deref().filter(|s| !s.is_empty()) {
        query = query.filter(col("status").eq(st));
    }

    match query.get().await {
        Ok(mut rows) => {
            rows.reverse();
            let (items, pagination) =
                paginate_slice(rows, qp.page.unwrap_or(1), qp.per_page.unwrap_or(20));
            response_success(
                json!({ "items": items, "pagination": pagination }),
                "Success",
                StatusCode::OK,
            )
        }
        Err(err) => {
            tracing::error!(?err, "failed to fetch admin orders");
            response_error("Unable to fetch orders.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `GET /admin/orders/{id}`
pub async fn order_show(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(order) = Order::find(id).await.ok().flatten() else {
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

/// `POST /admin/orders/{id}/status`
pub async fn order_update_status(
    Params(id): Params<u64>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    let Some(mut order) = Order::find(id).await.ok().flatten() else {
        return response_not_found();
    };

    let payload: UpdateOrderStatusRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid status payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let status = payload.status.trim().to_owned();
    if status.is_empty() {
        return response_error("Status is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    match Order::update(&mut order).status(status).await {
        Ok(_) => response_success(order, "Order status updated successfully.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to update order status");
            response_error(
                "Unable to update order status.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /admin/products`
pub async fn products_index(request: Request) -> (StatusCode, Json<Value>) {
    let qp: AdminListQuery = request.query().await.unwrap_or_default();
    match Product::query().order_by("id").get().await {
        Ok(mut rows) => {
            rows.reverse();
            let (items, pagination) =
                paginate_slice(rows, qp.page.unwrap_or(1), qp.per_page.unwrap_or(20));
            response_success(
                json!({ "items": items, "pagination": pagination }),
                "Success",
                StatusCode::OK,
            )
        }
        Err(err) => {
            tracing::error!(?err, "failed to fetch admin products");
            response_error(
                "Unable to fetch products.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /admin/brands`
pub async fn brands_index() -> (StatusCode, Json<Value>) {
    match Brand::query().order_by("name").get().await {
        Ok(rows) => {
            let items: Vec<Value> = rows.into_iter().map(|b| b.to_resource_json()).collect();
            ok(items)
        }
        Err(err) => {
            tracing::error!(?err, "failed to fetch admin brands");
            response_error("Unable to fetch brands.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `POST /admin/brands`
pub async fn brands_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: CreateBrandRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid brand payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match Brand::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .icon(payload.icon)
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(brand) => response_success(
            brand.to_resource_json(),
            "Brand created successfully.",
            StatusCode::CREATED,
        ),
        Err(err) => {
            tracing::error!(?err, "failed to create brand");
            response_error("Unable to create brand.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `GET /admin/categories`
pub async fn categories_index() -> (StatusCode, Json<Value>) {
    match Category::query().order_by("id").get().await {
        Ok(rows) => ok(rows),
        Err(err) => {
            tracing::error!(?err, "failed to fetch admin categories");
            response_error(
                "Unable to fetch categories.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `POST /admin/categories`
pub async fn categories_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: CreateCategoryRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error(
                "Invalid category payload.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }
    };

    match Category::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .parent_id(payload.parent_id)
        .is_active(payload.is_active.unwrap_or(true))
        .is_header_menu(payload.is_header_menu.unwrap_or(false))
        .await
    {
        Ok(cat) => response_success(cat, "Category created successfully.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create category");
            response_error(
                "Unable to create category.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /admin/clients`
pub async fn clients_index(request: Request) -> (StatusCode, Json<Value>) {
    let qp: AdminListQuery = request.query().await.unwrap_or_default();
    match Client::query().order_by("id").get().await {
        Ok(mut rows) => {
            rows.reverse();
            let (items, pagination) =
                paginate_slice(rows, qp.page.unwrap_or(1), qp.per_page.unwrap_or(20));
            response_success(
                json!({ "items": items, "pagination": pagination }),
                "Success",
                StatusCode::OK,
            )
        }
        Err(err) => {
            tracing::error!(?err, "failed to fetch admin clients");
            response_error("Unable to fetch clients.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}
