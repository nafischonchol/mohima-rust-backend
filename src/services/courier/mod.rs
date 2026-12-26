use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CourierProvider {
    Steadfast,
    Pathao,
    Redx,
    CarryBee,
    EliteMart,
}

impl CourierProvider {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_lowercase().as_str() {
            "steadfast" => Some(Self::Steadfast),
            "pathao" => Some(Self::Pathao),
            "redx" => Some(Self::Redx),
            "carrybee" => Some(Self::CarryBee),
            "elitemart" => Some(Self::EliteMart),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Steadfast => "steadfast",
            Self::Pathao => "pathao",
            Self::Redx => "redx",
            Self::CarryBee => "carrybee",
            Self::EliteMart => "elitemart",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParcelStatus {
    Pending,
    InTransit,
    Delivered,
    PartiallyDelivered,
    Cancelled,
    Returned,
    Unknown,
}

impl ParcelStatus {
    /// Map provider-specific status string to standard app status (matches PHP `ParcelStatusMapper`).
    pub fn map(provider: CourierProvider, raw_status: Option<&str>) -> Self {
        let Some(raw) = raw_status.map(str::trim).filter(|s| !s.is_empty()) else {
            return Self::Unknown;
        };
        let normalized = raw.to_lowercase();

        match provider {
            CourierProvider::Steadfast => match normalized.as_str() {
                "pending" | "hold" | "approval_pending" => Self::Pending,
                "in_transit"
                | "delivered_approval_pending"
                | "received_by_hub"
                | "dispatched" => Self::InTransit,
                "delivered" | "complete" => Self::Delivered,
                "partial_delivered" | "partially_delivered" => Self::PartiallyDelivered,
                "cancelled" | "cancel" => Self::Cancelled,
                "returned" | "return" | "return_in_transit" => Self::Returned,
                _ => Self::map_generic(&normalized),
            },
            CourierProvider::Pathao => match normalized.as_str() {
                "pending" | "pickup_requested" | "merchant_unverified" => Self::Pending,
                "in_transit"
                | "assigned_for_pickup"
                | "picked"
                | "received_at_hub"
                | "assigned_for_delivery" => Self::InTransit,
                "delivered" => Self::Delivered,
                "partial_delivered" | "partially_delivered" => Self::PartiallyDelivered,
                "cancelled" | "order_cancelled" => Self::Cancelled,
                "returned"
                | "return_received_at_hub"
                | "return_assigned_for_delivery" => Self::Returned,
                _ => Self::map_generic(&normalized),
            },
            _ => Self::map_generic(&normalized),
        }
    }

    fn map_generic(status: &str) -> Self {
        match status {
            "pending" => Self::Pending,
            "in_transit" | "shipped" => Self::InTransit,
            "delivered" => Self::Delivered,
            "partially_delivered" | "partial_delivered" => Self::PartiallyDelivered,
            "cancelled" | "canceled" => Self::Cancelled,
            "returned" => Self::Returned,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParcelBookingRequest {
    pub invoice: String,
    pub recipient_name: String,
    pub recipient_phone: String,
    pub recipient_address: String,
    pub cod_amount: f64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParcelBookingResult {
    pub provider: String,
    pub consignment_id: Option<String>,
    pub tracking_code: Option<String>,
    pub status: ParcelStatus,
    pub raw: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryStats {
    pub total_parcels: u64,
    pub delivered: u64,
    pub cancelled: u64,
    pub success_rate: f64,
}

impl DeliveryStats {
    pub fn calculate(total_parcels: u64, delivered: u64, cancelled: u64) -> Self {
        let success_rate = if total_parcels == 0 {
            0.0
        } else {
            ((delivered as f64 / total_parcels as f64) * 1000.0).round() / 10.0
        };
        Self {
            total_parcels,
            delivered,
            cancelled,
            success_rate,
        }
    }
}

/// Book a parcel via Steadfast API when configured, or return a clear configuration error.
pub async fn book_steadfast_parcel(
    req: &ParcelBookingRequest,
) -> Result<ParcelBookingResult, String> {
    let env = laravel::config::Env::from_process();
    let api_key = env.get::<String>("STEADFAST_API_KEY").unwrap_or_default();
    let secret_key = env.get::<String>("STEADFAST_SECRET_KEY").unwrap_or_default();

    if api_key.is_empty() || secret_key.is_empty() {
        return Err("Steadfast API credentials (STEADFAST_API_KEY / STEADFAST_SECRET_KEY) are not configured.".to_owned());
    }

    let client = reqwest::Client::new();
    let resp = client
        .post("https://portal.packzy.com/api/v1/create_order")
        .header("Api-Key", api_key)
        .header("Secret-Key", secret_key)
        .json(&json!({
            "invoice": req.invoice,
            "recipient_name": req.recipient_name,
            "recipient_phone": req.recipient_phone,
            "recipient_address": req.recipient_address,
            "cod_amount": req.cod_amount,
            "note": req.note,
        }))
        .send()
        .await
        .map_err(|e| format!("Steadfast request failed: {e}"))?;

    let body: Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid Steadfast response JSON: {e}"))?;

    let consignment = &body["consignment"];
    Ok(ParcelBookingResult {
        provider: CourierProvider::Steadfast.as_str().to_owned(),
        consignment_id: consignment["consignment_id"].as_u64().map(|id| id.to_string()),
        tracking_code: consignment["tracking_code"].as_str().map(ToOwned::to_owned),
        status: ParcelStatus::map(
            CourierProvider::Steadfast,
            consignment["status"].as_str(),
        ),
        raw: body,
    })
}
