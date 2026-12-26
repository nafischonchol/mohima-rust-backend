use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ProductQuestion {
    pub id: u64,
    pub product_id: u64,
    pub client_id: Option<u64>,
    pub asker_name: Option<String>,
    pub question: String,
    pub answer: Option<String>,
    pub likes_count: i32,
    pub is_published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
