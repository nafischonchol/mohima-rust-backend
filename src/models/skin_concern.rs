use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::responses::storage_url;

#[model]
pub struct SkinConcern {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub accent: Option<String>,
    pub image: Option<String>,
    pub description: Option<String>,
    pub benefits: Option<Value>,
    pub ingredients: Option<Value>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SkinConcern {
    pub fn to_resource_json(&self) -> Value {
        let sub_text = self
            .meta_description
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Targeted Skin Solution");

        json!({
            "id": self.slug,
            "name": self.name,
            "slug": self.slug,
            "icon": self.icon,
            "accent": self.accent,
            "image": storage_url(self.image.as_deref()),
            "sub_text": sub_text,
            "description": self.description,
            "benefits": self.benefits.clone().unwrap_or_else(|| json!([])),
            "ingredients": self.ingredients.clone().unwrap_or_else(|| json!([])),
        })
    }
}
