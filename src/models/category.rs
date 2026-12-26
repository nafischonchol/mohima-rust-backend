use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::responses::storage_url;

#[model]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub parent_id: Option<u64>,
    pub is_active: bool,
    pub is_header_menu: bool,
    pub meta_title: Option<String>,
    pub meta_keyword: Option<Value>,
    pub meta_description: Option<String>,
    pub meta_image: Option<String>,
    pub seo_bottom_content: Option<String>,
    pub seo_bottom_content_bn: Option<String>,
    pub faqs: Option<Value>,
    pub faqs_bn: Option<Value>,
    pub landing_headline: Option<String>,
    pub landing_subtitle: Option<String>,
    pub landing_video_url: Option<String>,
    pub landing_badge: Option<String>,
    pub landing_benefits: Option<Value>,
    pub landing_steps: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Category {
    /// Serialize matching PHP `CategoryResource` for header menu + children.
    pub fn to_menu_json(&self, children: &[&Category]) -> Value {
        let children_json: Vec<Value> = children
            .iter()
            .map(|c| {
                json!({
                    "id": c.id,
                    "name": c.name,
                    "slug": c.slug,
                    "parent_id": c.parent_id,
                    "icon": storage_url(c.icon.as_deref()),
                })
            })
            .collect();

        json!({
            "id": self.id,
            "name": self.name,
            "slug": self.slug,
            "icon": storage_url(self.icon.as_deref()),
            "is_header_menu": self.is_header_menu,
            "children": children_json,
        })
    }
}
