use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::responses::{ok, ok_message, response_error, response_not_found, response_success};
use crate::models::{
    BlogComment, Cart, ChatConversation, ChatMessage, Client, District, SearchLog, StoreSetting,
    Wishlist,
};

#[laravel::input]
#[derive(Debug)]
pub struct AdminChatReplyRequest {
    pub message: String,
}

/// DRY helper to read/write named settings in `store_settings`.
async fn get_setting(key: &str) -> (StatusCode, Json<Value>) {
    let val = StoreSetting::query()
        .filter(col("key").eq(key))
        .first()
        .await
        .ok()
        .flatten()
        .and_then(|s| s.value)
        .unwrap_or_else(|| json!({}));
    ok(val)
}

async fn save_setting(key: &str, request: Request) -> (StatusCode, Json<Value>) {
    let body: Value = match request.json() {
        Ok(v) => v,
        Err(_) => {
            return response_error("Invalid settings JSON.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if let Ok(Some(mut existing)) = StoreSetting::query().filter(col("key").eq(key)).first().await {
        let _ = StoreSetting::update(&mut existing).value(Some(body.clone())).await;
        return response_success(body, "Settings updated.", StatusCode::OK);
    }

    match StoreSetting::create()
        .key(key.to_owned())
        .value(Some(body.clone()))
        .await
    {
        Ok(_) => response_success(body, "Settings saved.", StatusCode::OK),
        Err(err) => {
            tracing::error!(?err, key, "failed to save setting");
            response_error("Unable to save settings.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}

// ---------- Banner Types & Settings Routes ----------

pub async fn banner_types() -> (StatusCode, Json<Value>) {
    ok(json!(["hero", "mid", "promo", "sidebar"]))
}

pub async fn storefront_settings_show() -> (StatusCode, Json<Value>) {
    get_setting("storefront-settings").await
}
pub async fn storefront_settings_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("storefront-settings", req).await
}

pub async fn shipping_settings_show() -> (StatusCode, Json<Value>) {
    get_setting("shipping-settings").await
}
pub async fn shipping_settings_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("shipping-settings", req).await
}

pub async fn seo_settings_show() -> (StatusCode, Json<Value>) {
    get_setting("seo-settings").await
}
pub async fn seo_settings_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("seo-settings", req).await
}

pub async fn business_profile_show() -> (StatusCode, Json<Value>) {
    get_setting("business-profile").await
}
pub async fn business_profile_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("business-profile", req).await
}

pub async fn home_value_props_show() -> (StatusCode, Json<Value>) {
    get_setting("home-value-props").await
}
pub async fn home_value_props_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("home-value-props", req).await
}

pub async fn courier_settings_show() -> (StatusCode, Json<Value>) {
    get_setting("courier-settings").await
}
pub async fn courier_settings_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("courier-settings", req).await
}

pub async fn ai_settings_show() -> (StatusCode, Json<Value>) {
    get_setting("ai-settings").await
}
pub async fn ai_settings_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("ai-settings", req).await
}

pub async fn social_auth_settings_show() -> (StatusCode, Json<Value>) {
    get_setting("social-auth-settings").await
}
pub async fn social_auth_settings_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("social-auth-settings", req).await
}

pub async fn social_settings_show() -> (StatusCode, Json<Value>) {
    get_setting("social-settings").await
}
pub async fn social_settings_update(req: Request) -> (StatusCode, Json<Value>) {
    save_setting("social-settings", req).await
}

// ---------- Customers, Suppliers, Locations ----------

pub async fn customers_index() -> (StatusCode, Json<Value>) {
    let mut rows = Client::query()
        .filter(col("type").eq("customer"))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn suppliers_index() -> (StatusCode, Json<Value>) {
    let mut rows = Client::query()
        .filter(col("type").eq("supplier"))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn districts_index() -> (StatusCode, Json<Value>) {
    let rows = District::query().order_by("name").get().await.unwrap_or_default();
    ok(rows)
}

// ---------- Carts, Wishlists, Search Logs, Blog Comments ----------

pub async fn carts_index() -> (StatusCode, Json<Value>) {
    let mut rows = Cart::query().order_by("id").get().await.unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn wishlists_index() -> (StatusCode, Json<Value>) {
    let mut rows = Wishlist::query().order_by("id").get().await.unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn search_logs_index() -> (StatusCode, Json<Value>) {
    let mut rows = SearchLog::query().order_by("hits").get().await.unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn blog_comments_index() -> (StatusCode, Json<Value>) {
    let mut rows = BlogComment::query()
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn blog_comments_destroy(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let Some(row) = BlogComment::find(id).await.ok().flatten() else {
        return response_not_found();
    };
    let _ = BlogComment::delete(row).await;
    ok_message("Comment deleted.")
}

// ---------- Live Chat (/admin/live-chat/*) ----------

pub async fn live_chat_conversations() -> (StatusCode, Json<Value>) {
    let mut rows = ChatConversation::query()
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    rows.reverse();
    ok(rows)
}

pub async fn live_chat_messages(Params(id): Params<u64>) -> (StatusCode, Json<Value>) {
    let rows = ChatMessage::query()
        .filter(col("conversation_id").eq(id))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();
    ok(rows)
}

pub async fn live_chat_reply(Params(id): Params<u64>, request: Request) -> (StatusCode, Json<Value>) {
    if ChatConversation::find(id).await.ok().flatten().is_none() {
        return response_not_found();
    }
    let payload: AdminChatReplyRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Message is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };
    if payload.message.trim().is_empty() {
        return response_error("Message cannot be empty.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    match ChatMessage::create()
        .conversation_id(id)
        .sender_type("admin".to_owned())
        .message(payload.message.trim().to_owned())
        .await
    {
        Ok(msg) => response_success(msg, "Reply sent.", StatusCode::CREATED),
        Err(err) => {
            tracing::error!(?err, "failed to send admin reply");
            response_error("Unable to send reply.", StatusCode::INTERNAL_SERVER_ERROR, None)
        }
    }
}
