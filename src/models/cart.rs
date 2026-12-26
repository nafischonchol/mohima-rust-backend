use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Cart {
    pub id: u64,
    pub visitor_id: String,
    pub client_id: Option<u64>,
    pub product_id: u64,
    pub product_variant_id: u64,
    pub quantity: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
