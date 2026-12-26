use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ChatMessage {
    pub id: u64,
    pub conversation_id: u64,
    pub sender_type: String,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
