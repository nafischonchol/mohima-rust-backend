use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::{Value, json};

#[model]
pub struct ProductVariant {
    pub id: u64,
    pub product_id: u64,
    pub sku: String,
    pub barcode: Option<String>,
    pub price: f64,
    pub purchase_price: Option<f64>,
    pub discount_price: Option<f64>,
    pub stock: i32,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ProductVariant {
    pub fn to_resource_json(&self) -> Value {
        json!({
            "id": self.id,
            "product_id": self.product_id,
            "sku": self.sku,
            "barcode": self.barcode,
            "price": self.price,
            "discount_price": self.discount_price,
            "stock": self.stock,
            "is_active": self.is_active,
        })
    }
}
