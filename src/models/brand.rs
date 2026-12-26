use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::responses::storage_url;

#[model]
pub struct Brand {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub authenticity_video_url: Option<String>,
    pub is_active: bool,
    pub meta_title: Option<String>,
    pub meta_keyword: Option<Value>,
    pub meta_description: Option<String>,
    pub meta_image: Option<String>,
    pub seo_bottom_content: Option<String>,
    pub seo_bottom_content_bn: Option<String>,
    pub faqs: Option<Value>,
    pub faqs_bn: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Brand {
    /// Serialize matching PHP `BrandResource`.
    pub fn to_resource_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "slug": self.slug,
            "slug_url": format!("{}-{}", self.slug, self.id),
            "icon": storage_url(self.icon.as_deref()),
            "icon_relative": self.icon,
            "authenticity_video_url": self.authenticity_video_url,
            "is_active": self.is_active,
            "meta_title": self.meta_title,
            "meta_keyword": self.meta_keyword.clone().unwrap_or_else(|| json!([])),
            "meta_description": self.meta_description,
            "meta_image": storage_url(self.meta_image.as_deref()),
            "meta_image_relative": self.meta_image,
            "seo_bottom_content": self.seo_bottom_content,
            "seo_bottom_content_bn": self.seo_bottom_content_bn,
            "faqs": self.faqs.clone().unwrap_or_else(|| json!([])),
            "faqs_bn": self.faqs_bn.clone().unwrap_or_else(|| json!([])),
            "created_at": self.created_at,
            "updated_at": self.updated_at,
        })
    }
}
