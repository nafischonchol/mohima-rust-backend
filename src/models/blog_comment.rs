use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct BlogComment {
    pub id: u64,
    pub blog_post_id: u64,
    pub client_id: Option<u64>,
    pub author_name: String,
    pub comment: String,
    pub is_approved: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
