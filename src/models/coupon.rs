use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Coupon {
    pub id: u64,
    pub code: String,
    pub title: Option<String>,
    pub r#type: String,
    pub value: f64,
    pub min_order_amount: f64,
    pub max_discount_amount: Option<f64>,
    pub is_active: bool,
    pub show_in_storefront_banner: bool,
    pub banner_text: Option<String>,
    pub banner_image: Option<String>,
    pub starts_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
