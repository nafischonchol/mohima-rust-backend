use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::responses::storage_url;

#[model]
pub struct Combo {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub price: f64,
    pub compare_at_price: Option<f64>,
    pub image: Option<String>,
    pub is_featured: bool,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Combo {
    pub fn to_resource_json(&self) -> Value {
        json!({
            "id": self.id,
            "title": self.title,
            "slug": self.slug,
            "slug_url": format!("{}-{}", self.slug, self.id),
            "description": self.description,
            "price": self.price,
            "compare_at_price": self.compare_at_price,
            "image": storage_url(self.image.as_deref()),
            "is_featured": self.is_featured,
            "is_active": self.is_active,
        })
    }
}
