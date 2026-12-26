use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::responses::{ok, response_error};
use crate::models::{District, SkinConcern, SkinType};

/// `GET /customer/skin-concerns`
pub async fn skin_concerns() -> (StatusCode, Json<Value>) {
    match SkinConcern::query()
        .filter(col("is_active").eq(true))
        .order_by("sort_order")
        .get()
        .await
    {
        Ok(rows) => {
            let items: Vec<Value> = rows.into_iter().map(|c| c.to_resource_json()).collect();
            ok(items)
        }
        Err(err) => {
            tracing::error!(?err, "failed to load skin concerns");
            response_error(
                "Unable to fetch skin concerns.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /customer/skin-types`
pub async fn skin_types() -> (StatusCode, Json<Value>) {
    match SkinType::query()
        .filter(col("is_active").eq(true))
        .order_by("sort_order")
        .get()
        .await
    {
        Ok(mut rows) => {
            rows.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then(a.name.cmp(&b.name)));
            let items: Vec<Value> = rows.into_iter().map(|t| t.to_resource_json()).collect();
            ok(items)
        }
        Err(err) => {
            tracing::error!(?err, "failed to load skin types");
            response_error(
                "Unable to fetch skin types.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /customer/districts`
pub async fn districts() -> (StatusCode, Json<Value>) {
    match District::query().order_by("name").get().await {
        Ok(rows) => {
            let items: Vec<Value> = rows.into_iter().map(|d| d.to_resource_json()).collect();
            ok(items)
        }
        Err(err) => {
            tracing::error!(?err, "failed to load districts");
            response_error(
                "Unable to fetch districts.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}
