use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ClientOtp {
    pub id: u64,
    pub phone: String,
    pub otp_code: String,
    pub purpose: String,
    pub expires_at: Timestamp,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
