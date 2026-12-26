use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ProductReview {
    pub id: u64,
    pub product_id: u64,
    pub client_id: Option<u64>,
    pub reviewer_name: Option<String>,
    pub rating: i32,
    pub comment: Option<String>,
    pub helpful_count: i32,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
