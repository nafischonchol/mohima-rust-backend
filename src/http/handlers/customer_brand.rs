use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::responses::{ok, response_error};
use crate::models::Brand;

#[laravel::query]
#[derive(Debug, Default)]
pub struct BrandQuery {
    pub search: Option<String>,
    pub per_page: Option<usize>,
}

/// `GET /customer/brands` — active brands ordered by name, optional `?search=`.
pub async fn index(request: Request) -> (StatusCode, Json<Value>) {
    let query_params: BrandQuery = request.query().await.unwrap_or_default();
    let search = query_params
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    match Brand::query()
        .filter(col("is_active").eq(true))
        .order_by("name")
        .get()
        .await
    {
        Ok(brands) => {
            let items: Vec<Value> = brands
                .into_iter()
                .filter(|b| match &search {
                    Some(term) => b.name.to_lowercase().contains(term),
                    None => true,
                })
                .map(|b| b.to_resource_json())
                .collect();

            ok(items)
        }
        Err(err) => {
            tracing::error!(?err, "failed to load brands");
            response_error("Unable to fetch brands.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `GET /customer/popular-brands` — up to `per_page` (default 8) active brands.
pub async fn popular_brands(request: Request) -> (StatusCode, Json<Value>) {
    let query_params: BrandQuery = request.query().await.unwrap_or_default();
    let per_page = query_params.per_page.unwrap_or(8).clamp(1, 50);

    match Brand::query()
        .filter(col("is_active").eq(true))
        .order_by("id")
        .limit(per_page as u64)
        .get()
        .await
    {
        Ok(brands) => {
            let items: Vec<Value> = brands.into_iter().map(|b| b.to_resource_json()).collect();
            ok(items)
        }
        Err(err) => {
            tracing::error!(?err, "failed to load popular brands");
            response_error(
                "Unable to fetch popular brands.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}
