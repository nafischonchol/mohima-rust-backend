use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::customer_category::{
    load_menu_categories_data, load_popular_categories_data,
};
use crate::http::handlers::customer_product::{catalog_feed as product_catalog_feed, load_active_products_page};
use crate::http::responses::{ok, ok_message, response_error, response_success};
use crate::models::{Banner, Brand, SkinConcern};

/// `GET /customer/storefront-settings`
pub async fn storefront_settings() -> (StatusCode, Json<Value>) {
    ok(json!({
        "mobile_otp_login_enabled": true,
        "social_login_enabled": true,
        "cod_enabled": true,
        "site_name": "Mohima Skin",
    }))
}

/// `GET /customer/business-profile`
pub async fn business_profile() -> (StatusCode, Json<Value>) {
    ok(json!({
        "name": "Mohima Skin",
        "email": "support@mohima.skin",
        "phone": "+8801700000000",
        "address": "Dhaka, Bangladesh",
    }))
}

/// `GET /customer/shipping-settings`
pub async fn shipping_settings() -> (StatusCode, Json<Value>) {
    ok(json!({
        "inside_dhaka_charge": 60.0,
        "outside_dhaka_charge": 120.0,
        "free_shipping_threshold": 2000.0,
    }))
}

/// `GET /customer/seo-settings`
pub async fn seo_settings() -> (StatusCode, Json<Value>) {
    ok(json!({
        "meta_title": "Mohima Skin — Authentic Korean & International Skincare",
        "meta_description": "Shop authentic skincare in Bangladesh with fast nationwide delivery.",
        "meta_keywords": ["skincare", "k-beauty", "mohima"],
    }))
}

/// `GET /customer/home-value-props`
pub async fn home_value_props() -> (StatusCode, Json<Value>) {
    ok(json!({
        "show_new": true,
        "new_days": 45,
        "show_bestseller": true,
        "bestseller_min_sales": 5,
        "items": [
            { "title": "100% Authentic", "subtitle": "Direct from Korea & official distributors" },
            { "title": "Fast Delivery", "subtitle": "Nationwide delivery across Bangladesh" },
            { "title": "Skin Consultation", "subtitle": "Expert routine guidance" },
        ]
    }))
}

/// `GET /customer/banners/{type}`
pub async fn banners_by_type(Params(banner_type): Params<String>) -> (StatusCode, Json<Value>) {
    match Banner::query()
        .filter(col("type").eq(banner_type.as_str()))
        .filter(col("is_active").eq(true))
        .order_by("id")
        .get()
        .await
    {
        Ok(mut rows) => {
            rows.reverse();
            let items: Vec<Value> = rows.into_iter().map(|b| b.to_resource_json()).collect();
            ok(items)
        }
        Err(err) => {
            tracing::error!(?err, "failed to load banners");
            response_error("Failed to fetch banners.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `GET /customer/home/above-the-fold`
pub async fn above_the_fold() -> (StatusCode, Json<Value>) {
    let (hero_res, pop_cats_res, menu_cats_res) = tokio::join!(
        Banner::query()
            .filter(col("type").eq("hero"))
            .filter(col("is_active").eq(true))
            .order_by("id")
            .get(),
        load_popular_categories_data(),
        load_menu_categories_data(),
    );

    let mut hero_banners = hero_res.unwrap_or_default();
    hero_banners.reverse();
    let hero_json: Vec<Value> = hero_banners
        .into_iter()
        .map(|b| b.to_resource_json())
        .collect();

    ok(json!({
        "hero_banners": hero_json,
        "popular_categories": pop_cats_res.unwrap_or_default(),
        "menu_categories": menu_cats_res.unwrap_or_default(),
        "home_value_props": {
            "show_new": true,
            "new_days": 45,
            "show_bestseller": true,
            "bestseller_min_sales": 5,
        },
        "coupon_banners": [],
        "shipping_settings": {
            "inside_dhaka_charge": 60.0,
            "outside_dhaka_charge": 120.0,
            "free_shipping_threshold": 2000.0,
        },
    }))
}

/// `GET /customer/home/curated-feed`
pub async fn curated_feed() -> (StatusCode, Json<Value>) {
    let (products_res, concerns_res, brands_res) = tokio::join!(
        load_active_products_page(12, 1, None, None, None),
        SkinConcern::query()
            .filter(col("is_active").eq(true))
            .order_by("sort_order")
            .get(),
        Brand::query()
            .filter(col("is_active").eq(true))
            .order_by("id")
            .limit(8)
            .get(),
    );

    let popular_products = products_res.map(|(items, _)| items).unwrap_or_default();
    let skin_concerns: Vec<Value> = concerns_res
        .unwrap_or_default()
        .into_iter()
        .map(|c| c.to_resource_json())
        .collect();
    let popular_brands: Vec<Value> = brands_res
        .unwrap_or_default()
        .into_iter()
        .map(|b| b.to_resource_json())
        .collect();

    ok(json!({
        "popular_products": popular_products,
        "skin_concerns": skin_concerns,
        "popular_brands": popular_brands,
        "featured_combos": [],
        "recent_blogs": [],
    }))
}

/// `GET /customer/home/catalog-feed`
pub async fn catalog_feed(request: Request) -> (StatusCode, Json<Value>) {
    product_catalog_feed(request).await
}

/// `GET /customer/visitor/session`
pub async fn visitor_session(request: Request) -> (StatusCode, Json<Value>) {
    let visitor_id = request
        .headers()
        .get("x-visitor-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    response_success(
        json!({ "visitor_id": visitor_id }),
        "Success",
        StatusCode::OK,
    )
}

/// `POST /customer/analytics/track-event`
pub async fn track_event() -> (StatusCode, Json<Value>) {
    ok_message("Event tracked.")
}
