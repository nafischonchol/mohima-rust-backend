use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct AccountTransaction {
    pub id: u64,
    pub account_id: u64,
    pub r#type: String,
    pub amount: f64,
    pub reference: Option<String>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
