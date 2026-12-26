use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Account {
    pub id: u64,
    pub name: String,
    pub account_number: Option<String>,
    pub r#type: String,
    pub balance: f64,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
