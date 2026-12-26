use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::responses::storage_url;

#[model]
pub struct Banner {
    pub id: u64,
    pub r#type: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub image: Option<String>,
    pub mobile_image: Option<String>,
    pub link: Option<String>,
    pub button_text: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Banner {
    pub fn to_resource_json(&self) -> Value {
        json!({
            "id": self.id,
            "type": self.r#type,
            "title": self.title,
            "subtitle": self.subtitle,
            "image": storage_url(self.image.as_deref()),
            "mobile_image": storage_url(self.mobile_image.as_deref()),
            "link": self.link,
            "button_text": self.button_text,
            "is_active": self.is_active,
            "sort_order": self.sort_order,
        })
    }
}
