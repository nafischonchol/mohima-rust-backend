use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Payment {
    pub id: u64,
    pub party_type: String,
    pub party_id: Option<u64>,
    pub account_id: Option<u64>,
    pub amount: f64,
    pub method: String,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
