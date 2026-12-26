use laravel::model::model;
use serde_json::{Value, json};

#[model]
pub struct District {
    pub id: u64,
    pub division_id: i32,
    pub name: String,
    pub bn_name: String,
    pub lat: Option<String>,
    pub lon: Option<String>,
}

impl District {
    pub fn to_resource_json(&self) -> Value {
        json!({
            "id": self.id,
            "division_id": self.division_id,
            "name": self.name,
            "bn_name": self.bn_name,
            "lat": self.lat,
            "lon": self.lon,
        })
    }
}
