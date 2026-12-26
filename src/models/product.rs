use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::responses::storage_url;
use crate::models::{Brand, Category, ProductVariant};

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub bangla_name: Option<String>,
    pub slug: String,
    pub description: Option<String>,
    pub short_description: Option<String>,
    pub category_id: u64,
    pub brand_id: Option<u64>,
    pub youtube_video_urls: Option<Value>,
    pub weight: Option<f64>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub meta_keywords: Option<Value>,
    pub meta_image: Option<String>,
    pub image: Option<String>,
    pub blur_image: Option<String>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Product {
    pub fn slug_url(&self) -> String {
        format!("{}-{}", self.slug, self.id)
    }

    /// Serialize matching PHP `Customer\ProductResource`.
    pub fn to_card_json(
        &self,
        variants: &[&ProductVariant],
        category: Option<&Category>,
        brand: Option<&Brand>,
    ) -> Value {
        let has_variants = if variants.len() > 1 {
            true
        } else if let Some(v) = variants.first() {
            !v.sku.is_empty() && !v.sku.contains("-default-")
        } else {
            false
        };

        let min_price = variants
            .iter()
            .map(|v| v.price)
            .reduce(f64::min)
            .unwrap_or(0.0);
        let max_price = variants
            .iter()
            .map(|v| v.price)
            .reduce(f64::max)
            .unwrap_or(0.0);
        let min_discount_price = variants
            .iter()
            .filter_map(|v| v.discount_price)
            .reduce(f64::min);
        let max_discount_price = variants
            .iter()
            .filter_map(|v| v.discount_price)
            .reduce(f64::max);
        let total_stock: i64 = variants.iter().map(|v| i64::from(v.stock)).sum();

        json!({
            "id": self.id,
            "name": self.name,
            "slug": self.slug,
            "slug_url": self.slug_url(),
            "category": category.map(|c| json!({
                "id": c.id,
                "name": c.name,
                "slug": c.slug,
            })),
            "brand": brand.map(|b| json!({
                "id": b.id,
                "name": b.name,
                "slug": b.slug,
            })),
            "thumbnail": storage_url(self.image.as_deref()),
            "blur_image": self.blur_image,
            "has_variants": has_variants,
            "product_variant_id": variants.first().map(|v| v.id),
            "min_price": min_price,
            "max_price": max_price,
            "min_discount_price": min_discount_price,
            "max_discount_price": max_discount_price,
            "total_stock": total_stock,
            "status": self.status,
            "rating": 0,
            "reviews_count": 0,
            "created_at": self.created_at,
            "is_new": true,
            "is_bestseller": false,
        })
    }
}
