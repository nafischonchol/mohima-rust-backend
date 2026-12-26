use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::{ok, ok_message, response_error, response_not_found, response_success};
use crate::models::{Banner, Brand, Category, Client, Coupon, Product, ProductVariant};

#[laravel::input]
#[derive(Debug)]
pub struct AdminProductRequest {
    pub name: String,
    pub slug: String,
    pub category_id: u64,
    pub brand_id: Option<u64>,
    pub description: Option<String>,
    pub short_description: Option<String>,
    pub status: Option<String>,
    pub price: Option<f64>,
    pub discount_price: Option<f64>,
    pub stock: Option<i32>,
    pub sku: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminBrandUpdateRequest {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub icon: Option<String>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminCategoryUpdateRequest {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub parent_id: Option<u64>,
    pub is_active: Option<bool>,
    pub is_header_menu: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminBannerRequest {
    pub r#type: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub image: Option<String>,
    pub link: Option<String>,
    pub button_text: Option<String>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdminCouponRequest {
    pub code: String,
    pub title: Option<String>,
    pub r#type: Option<String>,
    pub value: f64,
    pub min_order_amount: Option<f64>,
    pub max_discount_amount: Option<f64>,
    pub is_active: Option<bool>,
    pub show_in_storefront_banner: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct UpdateClientStatusRequest {
    pub is_active: Option<bool>,
    pub status: Option<String>,
}

// ---------- Products CRUD ----------

/// `POST /admin/products`
pub async fn products_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminProductRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid product payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let product = match Product::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .category_id(payload.category_id)
        .brand_id(payload.brand_id)
        .description(payload.description)
        .short_description(payload.short_description)
        .status(payload.status.unwrap_or_else(|| "active".to_owned()))
        .await
    {
        Ok(p) => p,
        Err(err) => {
            tracing::error!(?err, "failed to create product");
            return response_error("Unable to create product.", StatusCode::INTERNAL_SERVER_ERROR, None);
        }
    };

    let sku = payload
        .sku
        .unwrap_or_else(|| format!("SKU-{}-default-1", product.id));
    let _ = ProductVariant::create()
        .product_id(product.id)
        .sku(sku)
        .price(payload.price.unwrap_or(0.0))
        .discount_price(payload.discount_price)
        .stock(payload.stock.unwrap_or(0))
        .is_active(true)
        .await;

    response_success(product, "Product created successfully.", StatusCode::CREATED)
}

/// `GET /admin/products/{id}`
pub async fn products_show(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(product) = Product::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let variants = ProductVariant::query()
        .filter(col("product_id").eq(product.id))
        .get()
        .await
        .unwrap_or_default();

    let mut val = serde_json::to_value(&product).unwrap_or(Value::Null);
    if let Value::Object(ref mut map) = val {
        map.insert("variants".to_owned(), json!(variants));
    }
    ok(val)
}

/// `POST /admin/products/{id}`
pub async fn products_update(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(mut product) = Product::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: AdminProductRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid product payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let next_status = payload.status.unwrap_or_else(|| product.status.clone());
    let next_desc = payload.description.or_else(|| product.description.clone());
    let next_short = payload
        .short_description
        .or_else(|| product.short_description.clone());

    match Product::update(&mut product)
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .category_id(payload.category_id)
        .brand_id(payload.brand_id)
        .description(next_desc)
        .short_description(next_short)
        .status(next_status)
        .await
    {
        Ok(_) => response_success(product, "Product updated successfully.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to update product");
            response_error("Unable to update product.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `DELETE /admin/products/{id}`
pub async fn products_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(product) = Product::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = Product::delete(product).await;
    ok_message("Product deleted successfully.")
}

// ---------- Brands & Categories Update ----------

/// `PUT|POST /admin/brands/{id}`
pub async fn brands_update(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(mut brand) = Brand::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: AdminBrandUpdateRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid brand payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let next_name = payload.name.unwrap_or_else(|| brand.name.clone());
    let next_slug = payload.slug.unwrap_or_else(|| brand.slug.clone());
    let next_icon = payload.icon.or_else(|| brand.icon.clone());
    let next_active = payload.is_active.unwrap_or(brand.is_active);

    match Brand::update(&mut brand)
        .name(next_name)
        .slug(next_slug)
        .icon(next_icon)
        .is_active(next_active)
        .await
    {
        Ok(_) => response_success(brand.to_resource_json(), "Brand updated successfully.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to update brand");
            response_error("Unable to update brand.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `PUT|POST /admin/categories/{id}`
pub async fn categories_update(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(mut cat) = Category::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: AdminCategoryUpdateRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid category payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let next_name = payload.name.unwrap_or_else(|| cat.name.clone());
    let next_slug = payload.slug.unwrap_or_else(|| cat.slug.clone());
    let next_parent = payload.parent_id.or(cat.parent_id);
    let next_active = payload.is_active.unwrap_or(cat.is_active);
    let next_menu = payload.is_header_menu.unwrap_or(cat.is_header_menu);

    match Category::update(&mut cat)
        .name(next_name)
        .slug(next_slug)
        .parent_id(next_parent)
        .is_active(next_active)
        .is_header_menu(next_menu)
        .await
    {
        Ok(_) => response_success(cat, "Category updated successfully.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to update category");
            response_error("Unable to update category.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `PATCH|POST /admin/categories/{id}/toggle-header-menu`
pub async fn categories_toggle_header_menu(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(mut cat) = Category::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let next = !cat.is_header_menu;
    let _ = Category::update(&mut cat).is_header_menu(next).await;
    response_success(cat, "Category header menu toggled.", StatusCode::OK)
}

// ---------- Banners CRUD ----------

/// `GET /admin/banners`
pub async fn banners_index() -> (StatusCode, Json<Value>) {
    let rows = Banner::query().order_by("id").get().await.unwrap_or_default();
    let items: Vec<Value> = rows.iter().map(Banner::to_resource_json).collect();
    ok(items)
}

/// `POST /admin/banners`
pub async fn banners_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminBannerRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid banner payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match Banner::create()
        .r#type(payload.r#type)
        .title(payload.title)
        .subtitle(payload.subtitle)
        .image(payload.image)
        .link(payload.link)
        .button_text(payload.button_text)
        .is_active(payload.is_active.unwrap_or(true))
        .sort_order(0)
        .await
    {
        Ok(banner) => response_success(
            banner.to_resource_json(),
            "Banner created successfully.",
            StatusCode::CREATED,
        ),
        Err(err) => {
            tracing::error!(?err, "failed to create banner");
            response_error("Unable to create banner.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

// ---------- Coupons CRUD ----------

/// `GET /admin/coupons`
pub async fn coupons_index() -> (StatusCode, Json<Value>) {
    let rows = Coupon::query().order_by("id").get().await.unwrap_or_default();
    ok(rows)
}

/// `POST /admin/coupons`
pub async fn coupons_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdminCouponRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid coupon payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    match Coupon::create()
        .code(payload.code.trim().to_uppercase())
        .title(payload.title)
        .r#type(payload.r#type.unwrap_or_else(|| "fixed".to_owned()))
        .value(payload.value)
        .min_order_amount(payload.min_order_amount.unwrap_or(0.0))
        .max_discount_amount(payload.max_discount_amount)
        .is_active(payload.is_active.unwrap_or(true))
        .show_in_storefront_banner(payload.show_in_storefront_banner.unwrap_or(false))
        .await
    {
        Ok(coupon) => response_success(coupon, "Coupon created successfully.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create coupon");
            response_error("Unable to create coupon.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `DELETE /admin/coupons/{id}`
pub async fn coupons_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(coupon) = Coupon::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = Coupon::delete(coupon).await;
    ok_message("Coupon deleted successfully.")
}

// ---------- Clients Status ----------

/// `POST /admin/clients/{id}/status`
pub async fn clients_update_status(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(mut client) = Client::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: UpdateClientStatusRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid status payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let next_active = payload.is_active.unwrap_or(client.is_active);
    let next_status = payload.status.unwrap_or_else(|| client.status.clone());
    let _ = Client::update(&mut client)
        .is_active(next_active)
        .status(next_status)
        .await;
    response_success(client.to_auth_json(), "Client status updated.", StatusCode::OK)
}
