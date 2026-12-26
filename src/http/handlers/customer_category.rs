use std::collections::HashMap;

use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::{ok, response_error, storage_url};
use crate::models::Category;

const POPULAR_CATEGORY_DEFS: &[(&str, &str, &str)] = &[
    ("Cleanser", "cleansers", "cleansers"),
    ("Toner & Mist", "toners-mists", "toners-mists"),
    ("Serum & Ampoule", "serums-ampoules", "serums-ampoules"),
    ("Moisturizer", "moisturizers-creams", "moisturizers-creams"),
    ("Sun Care", "sun-care", "sun-care"),
    ("Mask", "masks-peels", "masks-peels"),
    ("Eye Care", "eye-cream-serum", "eye-care"),
    ("Lip Care", "lip-care-mask", "lip-care"),
    ("Hair Care", "hair-care", "hair-care"),
    ("Body Care", "body-care", "body-care"),
    ("Makeup", "makeup-complexion", "makeup-complexion"),
    ("Sets & Kits", "sets-kits", "sets-kits"),
];

/// `GET /customer/popular-categories` — curated 12 categories with DB ID lookup.
pub async fn load_popular_categories_data() -> laravel::Result<Vec<Value>> {
    let db_categories = Category::query().get().await?;
    let by_slug: HashMap<&str, u64> = db_categories
        .iter()
        .map(|c| (c.slug.as_str(), c.id))
        .collect();

    Ok(POPULAR_CATEGORY_DEFS
        .iter()
        .enumerate()
        .map(|(idx, (name, slug, icon_slug))| {
            let id = by_slug.get(slug).copied().unwrap_or(1000 + idx as u64);
            let icon_path = format!("categories/icons/{icon_slug}.webp");
            json!({
                "id": id,
                "name": name,
                "slug": slug,
                "icon": storage_url(Some(&icon_path)),
            })
        })
        .collect())
}

pub async fn popular_categories() -> (StatusCode, Json<Value>) {
    match load_popular_categories_data().await {
        Ok(items) => ok(items),
        Err(err) => {
            tracing::error!(?err, "failed to fetch categories for popular_categories");
            response_error(
                "Failed to fetch popular categories.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}

/// `GET /customer/menu-categories` — active header menu categories with active children tree.
pub async fn load_menu_categories_data() -> laravel::Result<Vec<Value>> {
    let active_categories = Category::query()
        .filter(col("is_active").eq(true))
        .order_by("id")
        .get()
        .await?;

    let mut children_by_parent: HashMap<u64, Vec<&Category>> = HashMap::new();
    for cat in &active_categories {
        if let Some(pid) = cat.parent_id {
            children_by_parent.entry(pid).or_default().push(cat);
        }
    }

    Ok(active_categories
        .iter()
        .filter(|cat| cat.is_header_menu)
        .map(|cat| {
            let children = children_by_parent
                .get(&cat.id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            cat.to_menu_json(children)
        })
        .collect())
}

pub async fn menu_categories() -> (StatusCode, Json<Value>) {
    match load_menu_categories_data().await {
        Ok(items) => ok(items),
        Err(err) => {
            tracing::error!(?err, "failed to fetch menu categories");
            response_error(
                "Failed to fetch menu categories.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            )
        }
    }
}
