use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::responses::storage_url;

#[model]
pub struct BlogPost {
    pub id: u64,
    pub blog_category_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: Option<String>,
    pub featured_image: Option<String>,
    pub is_featured: bool,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl BlogPost {
    pub fn to_resource_json(&self) -> Value {
        json!({
            "id": self.id,
            "blog_category_id": self.blog_category_id,
            "title": self.title,
            "slug": self.slug,
            "slug_url": format!("{}-{}", self.slug, self.id),
            "excerpt": self.excerpt,
            "content": self.content,
            "featured_image": storage_url(self.featured_image.as_deref()),
            "is_featured": self.is_featured,
            "status": self.status,
            "created_at": self.created_at,
            "updated_at": self.updated_at,
        })
    }
}
