use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LegalPage {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
