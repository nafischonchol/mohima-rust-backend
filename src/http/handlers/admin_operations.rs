use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};
use ulid::Ulid;

use crate::http::responses::{ok, response_error, response_not_found, response_success};
use crate::models::{
    Account, AccountTransaction, Adjustment, Attribute, Ingredient, Payment, ProductVariant,
    Purchase, StoreSetting, Unit,
};

#[laravel::input]
#[derive(Debug)]
pub struct IngredientRequest {
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AttributeRequest {
    pub name: String,
    pub slug: String,
    pub values: Option<Vec<String>>,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct UnitRequest {
    pub name: String,
    pub short_name: String,
    pub is_active: Option<bool>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AccountRequest {
    pub name: String,
    pub account_number: Option<String>,
    pub r#type: Option<String>,
    pub balance: Option<f64>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AddFundsRequest {
    pub amount: f64,
    pub reference: Option<String>,
    pub note: Option<String>,
}

#[laravel::input]
#[derive(Debug, serde::Serialize)]
pub struct PurchaseItemInput {
    pub product_variant_id: u64,
    pub quantity: i32,
    pub unit_cost: f64,
}

#[laravel::input]
#[derive(Debug)]
pub struct PurchaseRequest {
    pub supplier_name: Option<String>,
    pub paid_amount: Option<f64>,
    pub items: Vec<PurchaseItemInput>,
}

#[laravel::input]
#[derive(Debug)]
pub struct AdjustmentRequest {
    pub product_variant_id: u64,
    pub r#type: String,
    pub quantity: i32,
    pub reason: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct PaymentRequest {
    pub party_id: Option<u64>,
    pub account_id: Option<u64>,
    pub amount: f64,
    pub method: Option<String>,
    pub note: Option<String>,
}

// ---------- Ingredients, Attributes, Units ----------

pub async fn ingredients_index() -> (StatusCode, Json<Value>) {
    let rows = Ingredient::query().order_by("name").get().await.unwrap_or_default();
    ok(rows)
}

pub async fn ingredients_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: IngredientRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid ingredient payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };

    match Ingredient::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .description(payload.description)
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(created, "Ingredient created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create ingredient");
            response_error("Unable to create ingredient.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn attributes_index() -> (StatusCode, Json<Value>) {
    let rows = Attribute::query().order_by("name").get().await.unwrap_or_default();
    ok(rows)
}

pub async fn attributes_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AttributeRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid attribute payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };

    let values_json = payload.values.map(|v| json!(v));
    match Attribute::create()
        .name(payload.name.trim().to_owned())
        .slug(payload.slug.trim().to_owned())
        .values(values_json)
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(created, "Attribute created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create attribute");
            response_error("Unable to create attribute.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

/// `GET /customer/attributes/{slug}/values`
pub async fn customer_attribute_values(Params(slug): Params<String>) -> (StatusCode, Json<Value>) {
    let Some(attr) = Attribute::query()
        .filter(col("slug").eq(slug.as_str()))
        .filter(col("is_active").eq(true))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return response_not_found();
    };
    ok(attr.values.unwrap_or_else(|| json!([])))
}

pub async fn units_index() -> (StatusCode, Json<Value>) {
    let rows = Unit::query().order_by("name").get().await.unwrap_or_default();
    ok(rows)
}

pub async fn units_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: UnitRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid unit payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };

    match Unit::create()
        .name(payload.name.trim().to_owned())
        .short_name(payload.short_name.trim().to_owned())
        .is_active(payload.is_active.unwrap_or(true))
        .await
    {
        Ok(created) => response_success(created, "Unit created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create unit");
            response_error("Unable to create unit.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

// ---------- Accounts & Transactions ----------

pub async fn accounts_index() -> (StatusCode, Json<Value>) {
    let rows = Account::query().order_by("id").get().await.unwrap_or_default();
    ok(rows)
}

pub async fn accounts_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AccountRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid account payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };

    match Account::create()
        .name(payload.name.trim().to_owned())
        .account_number(payload.account_number)
        .r#type(payload.r#type.unwrap_or_else(|| "cash".to_owned()))
        .balance(payload.balance.unwrap_or(0.0))
        .is_active(true)
        .await
    {
        Ok(created) => response_success(created, "Account created.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create account");
            response_error("Unable to create account.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn accounts_add_funds(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(mut account) = Account::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let payload: AddFundsRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid funds payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };
    if payload.amount <= 0.0 {
        return response_error("Amount must be greater than zero.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let next_balance = account.balance + payload.amount;
    let _ = Account::update(&mut account).balance(next_balance).await;
    let _ = AccountTransaction::create()
        .account_id(account.id)
        .r#type("credit".to_owned())
        .amount(payload.amount)
        .reference(payload.reference)
        .note(payload.note)
        .await;

    response_success(account, "Funds added successfully.", StatusCode::OK)
}

pub async fn accounts_transactions() -> (StatusCode, Json<Value>) {
    let mut rows = AccountTransaction::query()
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    ok(rows)
}

// ---------- Purchases & Stock Adjustments ----------

pub async fn purchases_index() -> (StatusCode, Json<Value>) {
    let mut rows = Purchase::query().order_by("id").get().await.unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn purchases_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: PurchaseRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid purchase payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };
    if payload.items.is_empty() {
        return response_error("Purchase items are required.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let mut total_amount = 0.0_f64;
    for item in &payload.items {
        if item.quantity < 1 || item.unit_cost < 0.0 {
            return response_error("Invalid purchase item quantity or cost.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
        total_amount += f64::from(item.quantity) * item.unit_cost;
    }

    for item in &payload.items {
        if let Some(mut variant) = ProductVariant::find(item.product_variant_id).await.ok().flatten() {
            let next_stock = variant.stock + item.quantity;
            let _ = ProductVariant::update(&mut variant).stock(next_stock).await;
        }
    }

    let ref_no = format!("PO-{}", Ulid::generate());
    let items_json = serde_json::to_value(&payload.items).ok();
    match Purchase::create()
        .reference_no(ref_no)
        .supplier_name(payload.supplier_name)
        .total_amount(total_amount)
        .paid_amount(payload.paid_amount.unwrap_or(0.0))
        .status("received".to_owned())
        .items(items_json)
        .await
    {
        Ok(created) => response_success(created, "Purchase recorded.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create purchase");
            response_error("Unable to record purchase.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn adjustments_index() -> (StatusCode, Json<Value>) {
    let mut rows = Adjustment::query().order_by("id").get().await.unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn adjustments_store(request: Request) -> (StatusCode, Json<Value>) {
    let payload: AdjustmentRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid adjustment payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };
    if payload.quantity < 1 {
        return response_error("Quantity must be at least 1.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    let Some(mut variant) = ProductVariant::find(payload.product_variant_id).await.ok().flatten() else {
        return response_not_found();
    };

    let adj_type = payload.r#type.trim().to_lowercase();
    let next_stock = match adj_type.as_str() {
        "addition" | "increase" => variant.stock + payload.quantity,
        "subtraction" | "decrease" => (variant.stock - payload.quantity).max(0),
        _ => return response_error("Adjustment type must be addition or subtraction.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };

    let _ = ProductVariant::update(&mut variant).stock(next_stock).await;
    match Adjustment::create()
        .product_variant_id(variant.id)
        .r#type(adj_type)
        .quantity(payload.quantity)
        .reason(payload.reason)
        .await
    {
        Ok(created) => response_success(created, "Stock adjusted.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to create adjustment");
            response_error("Unable to save adjustment.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

// ---------- Customer & Supplier Payments (DRY shared helper) ----------

async fn list_payments(party_type: &str) -> (StatusCode, Json<Value>) {
    let mut rows = Payment::query()
        .filter(col("party_type").eq(party_type))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    ok(rows)
}

async fn create_payment(party_type: &str, request: Request) -> (StatusCode, Json<Value>) {
    let payload: PaymentRequest = match request.json() {
        Ok(p) => p,
        Err(_) => return response_error("Invalid payment payload.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };
    if payload.amount <= 0.0 {
        return response_error("Amount must be greater than zero.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    match Payment::create()
        .party_type(party_type.to_owned())
        .party_id(payload.party_id)
        .account_id(payload.account_id)
        .amount(payload.amount)
        .method(payload.method.unwrap_or_else(|| "cash".to_owned()))
        .note(payload.note)
        .await
    {
        Ok(created) => response_success(created, "Payment recorded.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to record payment");
            response_error("Unable to record payment.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

pub async fn customer_payments_index() -> (StatusCode, Json<Value>) {
    list_payments("customer").await
}

pub async fn customer_payments_store(request: Request) -> (StatusCode, Json<Value>) {
    create_payment("customer", request).await
}

pub async fn supplier_payments_index() -> (StatusCode, Json<Value>) {
    list_payments("supplier").await
}

pub async fn supplier_payments_store(request: Request) -> (StatusCode, Json<Value>) {
    create_payment("supplier", request).await
}

// ---------- Store Settings (DRY key-value JSON store) ----------

pub async fn settings_show(Params(key): Params<String>) -> (StatusCode, Json<Value>) {
    let val = StoreSetting::query()
        .filter(col("key").eq(key.as_str()))
        .first()
        .await
        .ok()
        .flatten()
        .and_then(|s| s.value)
        .unwrap_or_else(|| json!({}));
    ok(val)
}

pub async fn settings_update(Params(key): Params<String>, request: Request) -> (StatusCode, Json<Value>) {
    let body: Value = match request.json() {
        Ok(v) => v,
        Err(_) => return response_error("Invalid settings JSON.", StatusCode::UNPROCESSABLE_ENTITY, None),
    };

    if let Ok(Some(mut existing)) = StoreSetting::query()
        .filter(col("key").eq(key.as_str()))
        .first()
        .await
    {
        let _ = StoreSetting::update(&mut existing).value(Some(body.clone())).await;
        return response_success(body, "Settings updated.", StatusCode::OK);
    }

    match StoreSetting::create().key(key).value(Some(body.clone())).await {
        Ok(_) => response_success(body, "Settings saved.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, "failed to save store setting");
            response_error("Unable to save settings.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}
