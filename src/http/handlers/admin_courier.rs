use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::{ok, response_error, response_not_found, response_success};
use crate::models::Order;
use crate::services::courier::{
    CourierProvider, ParcelBookingRequest, ParcelStatus, book_steadfast_parcel,
};

#[laravel::input]
#[derive(Debug)]
pub struct BookCourierRequest {
    pub provider: Option<String>,
    pub note: Option<String>,
}

/// `GET /admin/courier/providers`
pub async fn providers() -> (StatusCode, Json<Value>) {
    ok(json!([
        { "id": "steadfast", "name": "Steadfast Courier" },
        { "id": "pathao", "name": "Pathao Courier" },
        { "id": "redx", "name": "RedX" },
        { "id": "carrybee", "name": "CarryBee" },
        { "id": "elitemart", "name": "EliteMart" },
    ]))
}

/// `POST /admin/courier/orders/{id}/book`
pub async fn book_order(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    let Some(mut order) = Order::find(id).await.ok().flatten() else {
        return response_not_found();
    };

    let payload: BookCourierRequest = request.json().unwrap_or(BookCourierRequest {
        provider: None,
        note: None,
    });
    let provider_str = payload.provider.as_deref().unwrap_or("steadfast");
    let Some(provider) = CourierProvider::parse(provider_str) else {
        return response_error("Unsupported courier provider.", StatusCode::UNPROCESSABLE_ENTITY, None);
    };

    let snapshot = order.client_snapshot.clone().unwrap_or_else(|| json!({}));
    let booking_req = ParcelBookingRequest {
        invoice: order.invoice_no.clone(),
        recipient_name: snapshot["name"].as_str().unwrap_or("Customer").to_owned(),
        recipient_phone: snapshot["phone"].as_str().unwrap_or("").to_owned(),
        recipient_address: snapshot["address"].as_str().unwrap_or("").to_owned(),
        cod_amount: (order.grand_total - order.paid_amount).max(0.0),
        note: payload.note,
    };

    match provider {
        CourierProvider::Steadfast => match book_steadfast_parcel(&booking_req).await {
            Ok(result) => {
                let _ = Order::update(&mut order)
                    .parcel_booking_status(Some("booked".to_owned()))
                    .latest_courier_provider(Some("steadfast".to_owned()))
                    .await;
                response_success(result, "Parcel booked with Steadfast.", StatusCode::OK)
            }
            Err(msg) => response_error(msg, StatusCode::UNPROCESSABLE_ENTITY, None),
        },
        _ => response_error(
            format!("{} booking adapter is configured via webhooks/API keys.", provider.as_str()),
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        ),
    }
}

/// `POST /webhooks/courier/{provider}`
pub async fn courier_webhook(
    Params(provider_raw): Params<String>,
    request: Request,
) -> (StatusCode, Json<Value>) {
    let Some(provider) = CourierProvider::parse(&provider_raw) else {
        return response_error("Unknown courier provider.", StatusCode::BAD_REQUEST, None);
    };

    let body: Value = request.json().unwrap_or_else(|_| json!({}));
    let mapped = ParcelStatus::map(provider, body["status"].as_str());

    response_success(
        json!({
            "provider": provider.as_str(),
            "mapped_status": mapped,
        }),
        "Courier webhook processed.",
        StatusCode::OK,
    )
}
