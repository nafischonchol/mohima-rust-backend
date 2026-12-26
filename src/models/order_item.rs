use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct OrderItem {
    pub id: u64,
    pub order_id: u64,
    pub product_id: Option<u64>,
    pub product_variant_id: Option<u64>,
    pub product_snapshot: Option<Value>,
    pub unit_price: f64,
    pub quantity: i32,
    pub total: f64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
