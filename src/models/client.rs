use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

#[model]
pub struct Client {
    pub id: u64,
    pub name: String,
    pub phone: Option<String>,
    pub phone_verified_at: Option<Timestamp>,
    pub email: Option<String>,
    pub username: Option<String>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    pub google_id: Option<String>,
    pub facebook_id: Option<String>,
    pub avatar: Option<String>,
    pub gender: Option<String>,
    pub r#type: String,
    pub balance: f64,
    pub address: Option<String>,
    pub is_active: bool,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Client {
    /// Serialize client fields matching PHP `AuthService::generateAuthResponse`.
    pub fn to_auth_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "email": self.email,
            "username": self.username,
            "phone": self.phone,
            "avatar": self.avatar,
            "address": self.address,
            "status": self.status,
            "type": self.r#type,
        })
    }
}
