use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Wishlist {
    pub id: u64,
    pub client_id: Option<u64>,
    pub guest_token: Option<String>,
    pub product_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
