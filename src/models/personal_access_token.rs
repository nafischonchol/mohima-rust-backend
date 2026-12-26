use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub tokenable_type: String,
    pub tokenable_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub abilities: Option<String>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
