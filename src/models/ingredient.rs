use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Ingredient {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
