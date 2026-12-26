use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ClientAddress {
    pub id: u64,
    pub client_id: u64,
    pub name: String,
    pub phone: String,
    pub address: String,
    pub city: String,
    pub label: String,
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
