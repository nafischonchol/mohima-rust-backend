use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

#[model]
pub struct SkinType {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub characteristics: Option<Value>,
    pub recommended_ingredients: Option<Value>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SkinType {
    pub fn to_resource_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "slug": self.slug,
        })
    }
}
