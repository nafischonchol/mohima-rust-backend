use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::Value;

use crate::http::responses::{extract_id_from_slug, ok, response_not_found};
use crate::models::{BlogCategory, BlogPost, Combo};

/// `GET /customer/blogs`
pub async fn blogs_index() -> (StatusCode, Json<Value>) {
    let mut rows = BlogPost::query()
        .filter(col("status").eq("published"))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    let items: Vec<Value> = rows.iter().map(BlogPost::to_resource_json).collect();
    ok(items)
}

/// `GET /customer/blogs/categories`
pub async fn blog_categories() -> (StatusCode, Json<Value>) {
    let rows = BlogCategory::query()
        .filter(col("is_active").eq(true))
        .order_by("name")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

/// `GET /customer/blogs/featured`
pub async fn blogs_featured() -> (StatusCode, Json<Value>) {
    let rows = BlogPost::query()
        .filter(col("status").eq("published"))
        .filter(col("is_featured").eq(true))
        .order_by("id")
        .limit(6)
        .get()
        .await
        .unwrap_or_default();
    let items: Vec<Value> = rows.iter().map(BlogPost::to_resource_json).collect();
    ok(items)
}

/// `GET /customer/blogs/recent`
pub async fn blogs_recent() -> (StatusCode, Json<Value>) {
    let mut rows = BlogPost::query()
        .filter(col("status").eq("published"))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    rows.truncate(6);
    let items: Vec<Value> = rows.iter().map(BlogPost::to_resource_json).collect();
    ok(items)
}

/// Resolve a published blog post by exact `slug` or `{slug}-{id}` (`slug_url`).
pub async fn find_published_blog(slug_or_id: &str) -> Option<BlogPost> {
    if let Ok(Some(post)) = BlogPost::query()
        .filter(col("slug").eq(slug_or_id))
        .filter(col("status").eq("published"))
        .first()
        .await
    {
        return Some(post);
    }

    let id = extract_id_from_slug(slug_or_id)?;
    BlogPost::query()
        .filter(col("id").eq(id))
        .filter(col("status").eq("published"))
        .first()
        .await
        .ok()
        .flatten()
}

/// `GET /customer/blogs/{slug}`
pub async fn blog_show(Params(slug): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(post) = find_published_blog(&slug).await else {
        return response_not_found();
    };
    ok(post.to_resource_json())
}

/// `GET /customer/combos`
pub async fn combos_index() -> (StatusCode, Json<Value>) {
    let mut rows = Combo::query()
        .filter(col("is_active").eq(true))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    let items: Vec<Value> = rows.iter().map(Combo::to_resource_json).collect();
    ok(items)
}

/// `GET /customer/combos/featured`
pub async fn combos_featured() -> (StatusCode, Json<Value>) {
    let rows = Combo::query()
        .filter(col("is_active").eq(true))
        .filter(col("is_featured").eq(true))
        .order_by("id")
        .limit(8)
        .get()
        .await
        .unwrap_or_default();
    let items: Vec<Value> = rows.iter().map(Combo::to_resource_json).collect();
    ok(items)
}

/// `GET /customer/combos/{slug_url}`
pub async fn combo_show(Params(slug_url): Params<String>) -> (StatusCode, Json<Value>) {
    let combo = match extract_id_from_slug(&slug_url) {
        Some(id) => Combo::query()
            .filter(col("id").eq(id))
            .filter(col("is_active").eq(true))
            .first()
            .await
            .ok()
            .flatten(),
        None => Combo::query()
            .filter(col("slug").eq(slug_url.as_str()))
            .filter(col("is_active").eq(true))
            .first()
            .await
            .ok()
            .flatten(),
    };

    let Some(combo) = combo else {
        return response_not_found();
    };
    ok(combo.to_resource_json())
}
