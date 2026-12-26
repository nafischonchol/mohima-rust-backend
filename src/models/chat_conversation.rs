use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ChatConversation {
    pub id: u64,
    pub client_id: Option<u64>,
    pub visitor_id: Option<String>,
    pub channel: String,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
