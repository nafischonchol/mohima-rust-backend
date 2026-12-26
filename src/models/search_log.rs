use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct SearchLog {
    pub id: u64,
    pub keyword: String,
    pub hits: i32,
    pub clicks: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
