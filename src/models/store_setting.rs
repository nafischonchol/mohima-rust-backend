use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct StoreSetting {
    pub id: u64,
    pub key: String,
    pub value: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
