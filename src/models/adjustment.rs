use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Adjustment {
    pub id: u64,
    pub product_variant_id: u64,
    pub r#type: String,
    pub quantity: i32,
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
