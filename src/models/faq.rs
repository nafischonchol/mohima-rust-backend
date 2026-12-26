use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Faq {
    pub id: u64,
    pub question: String,
    pub answer: String,
    pub category: Option<String>,
    pub sort_order: i32,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
