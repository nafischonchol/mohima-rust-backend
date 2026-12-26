use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct Order {
    pub id: u64,
    pub invoice_no: String,
    pub client_id: Option<u64>,
    pub client_snapshot: Option<Value>,
    pub total_amount: f64,
    pub discount_amount: f64,
    pub grand_total: f64,
    pub tax_amount: f64,
    pub delivery_charge: Option<f64>,
    pub paid_amount: f64,
    pub change_amount: f64,
    pub status: String,
    pub parcel_booking_status: Option<String>,
    pub latest_courier_provider: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
