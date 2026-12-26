use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct Purchase {
    pub id: u64,
    pub reference_no: String,
    pub supplier_name: Option<String>,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub status: String,
    pub items: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
