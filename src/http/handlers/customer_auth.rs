use laravel::db::col;
use laravel::http::StatusCode;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::auth::{TokenActor, constant_time_eq, issue_sanctum_token};
use crate::http::responses::{response_error, response_success};
use crate::jobs::MergeWishlistJob;
use crate::models::{Client, ClientOtp};

#[laravel::input]
#[derive(Debug)]
pub struct RegisterRequest {
    pub name: String,
    pub phone: String,
    pub password: String,
}

#[laravel::input]
#[derive(Debug)]
pub struct LoginRequest {
    pub login: String,
    pub password: String,
}

#[laravel::input]
#[derive(Debug)]
pub struct SendOtpRequest {
    pub phone: String,
    pub purpose: Option<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct LoginOtpRequest {
    pub phone: String,
    pub otp: String,
    pub name: Option<String>,
    pub password: Option<String>,
}

/// Strip everything except digits and `+`, then normalize Bangladeshi mobile numbers to `01XXXXXXXXX`.
pub fn normalize_bd_phone(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();

    let stripped = clean
        .strip_prefix("+880")
        .or_else(|| clean.strip_prefix("880"))
        .or_else(|| clean.strip_prefix('0'))
        .unwrap_or(&clean);

    if stripped.len() == 10
        && stripped.starts_with('1')
        && stripped.as_bytes()[1] >= b'3'
        && stripped.chars().all(|c| c.is_ascii_digit())
    {
        format!("0{stripped}")
    } else {
        clean
    }
}

/// Return all common Bangladeshi phone representations for lookup parity with PHP.
fn phone_variants(raw: &str) -> Vec<String> {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    let normalized = normalize_bd_phone(&clean);
    let without_zero = normalized.strip_prefix('0').unwrap_or(&normalized);

    let mut variants = vec![
        clean,
        normalized.clone(),
        without_zero.to_owned(),
        format!("+880{without_zero}"),
        format!("880{without_zero}"),
    ];
    variants.sort();
    variants.dedup();
    variants
}

async fn find_client_by_phone(raw: &str) -> Option<Client> {
    for candidate in phone_variants(raw) {
        if let Ok(Some(client)) = Client::query()
            .filter(col("phone").eq(candidate))
            .first()
            .await
        {
            return Some(client);
        }
    }
    None
}

async fn build_auth_response(
    client: &Client,
    guest_token: Option<&str>,
    message: &str,
    status: StatusCode,
) -> (StatusCode, Json<Value>) {
    if let Some(gt) = guest_token.map(str::trim).filter(|s| !s.is_empty()) {
        let _ = MergeWishlistJob {
            client_id: client.id,
            guest_token: gt.to_owned(),
        }
        .dispatch()
        .await;
    }

    let token = match issue_sanctum_token(TokenActor::Client, client.id, "customer_token").await {
        Ok(token) => token,
        Err(err) => {
            tracing::error!(?err, "failed to issue sanctum token");
            return response_error(
                "Unable to issue authentication token.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            );
        }
    };

    response_success(
        json!({
            "token": token,
            "client": client.to_auth_json(),
        }),
        message,
        status,
    )
}

/// `POST /customer/register` — matches PHP `AuthController::register`.
pub async fn register(request: Request) -> (StatusCode, Json<Value>) {
    let guest_token = request
        .headers()
        .get("x-visitor-id")
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned);

    let payload: RegisterRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error(
                "Invalid registration payload.",
                StatusCode::UNPROCESSABLE_ENTITY,
                None,
            );
        }
    };

    let name = payload.name.trim();
    if name.is_empty() {
        return response_error("Name is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
    }

    if payload.password.len() < 6 {
        return response_error(
            "Password must be at least 6 characters.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let normalized_phone = normalize_bd_phone(&payload.phone);
    if normalized_phone.len() < 10 {
        return response_error(
            "Please provide a valid mobile number.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    if find_client_by_phone(&normalized_phone).await.is_some() {
        return response_error(
            "An account with this mobile number already exists. Please sign in.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let hashed_password = match laravel::hash::make(&payload.password).await {
        Ok(hash) => hash,
        Err(err) => {
            tracing::error!(?err, "failed to hash customer password");
            return response_error(
                "Unable to process registration.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            );
        }
    };

    let client = match Client::create()
        .name(name.to_owned())
        .phone(Some(normalized_phone))
        .password(Some(hashed_password))
        .r#type("customer".to_owned())
        .balance(0.0)
        .is_active(true)
        .status("approved".to_owned())
        .await
    {
        Ok(client) => client,
        Err(err) => {
            tracing::error!(?err, "failed to create client");
            return response_error(
                "Unable to create account.",
                StatusCode::INTERNAL_SERVER_ERROR,
                None,
            );
        }
    };

    build_auth_response(
        &client,
        guest_token.as_deref(),
        "Account created and logged in successfully.",
        StatusCode::CREATED,
    )
    .await
}

/// `POST /customer/login` — matches PHP `AuthController::login`.
pub async fn login(request: Request) -> (StatusCode, Json<Value>) {
    let guest_token = request
        .headers()
        .get("x-visitor-id")
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned);

    let payload: LoginRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error(
                "Invalid login credentials or password.",
                StatusCode::UNAUTHORIZED,
                None,
            );
        }
    };

    let login_id = payload.login.trim();
    if login_id.is_empty() || payload.password.is_empty() {
        return response_error(
            "Invalid login credentials or password.",
            StatusCode::UNAUTHORIZED,
            None,
        );
    }

    let mut client = Client::query()
        .filter(col("email").eq(login_id))
        .first()
        .await
        .ok()
        .flatten();

    if client.is_none() {
        client = Client::query()
            .filter(col("username").eq(login_id))
            .first()
            .await
            .ok()
            .flatten();
    }

    if client.is_none() {
        client = find_client_by_phone(login_id).await;
    }

    let Some(client) = client else {
        return response_error(
            "Invalid login credentials or password.",
            StatusCode::UNAUTHORIZED,
            None,
        );
    };

    let password_valid = match client.password.as_ref() {
        Some(hash) => laravel::hash::check(&payload.password, hash).await,
        None => false,
    };

    if !password_valid {
        return response_error(
            "Invalid login credentials or password.",
            StatusCode::UNAUTHORIZED,
            None,
        );
    }

    match client.status.as_str() {
        "approved" => {}
        "pending" => {
            return response_error(
                "Your account is pending admin approval. Please wait for review.",
                StatusCode::FORBIDDEN,
                None,
            );
        }
        "rejected" => {
            return response_error(
                "Your account application was rejected. Please contact support.",
                StatusCode::FORBIDDEN,
                None,
            );
        }
        _ => {
            return response_error(
                "Your account is not approved or inactive.",
                StatusCode::FORBIDDEN,
                None,
            );
        }
    }

    if !client.is_active {
        return response_error(
            "Your account is currently inactive.",
            StatusCode::FORBIDDEN,
            None,
        );
    }

    build_auth_response(
        &client,
        guest_token.as_deref(),
        "Logged in successfully.",
        StatusCode::OK,
    )
    .await
}

fn generate_six_digit_otp() -> String {
    let bytes = ulid::Ulid::generate().0.to_be_bytes();
    let num = u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) % 900_000 + 100_000;
    num.to_string()
}

async fn verify_and_consume_otp(phone: &str, code: &str) -> bool {
    let normalized = normalize_bd_phone(phone);
    let now: laravel::time::Timestamp = laravel::now().into();

    let rows = ClientOtp::query()
        .filter(col("phone").eq(normalized.as_str()))
        .order_by("id")
        .get()
        .await
        .unwrap_or_default();

    for mut row in rows.into_iter().rev() {
        if row.used_at.is_some() || row.expires_at < now {
            continue;
        }
        if constant_time_eq(&row.otp_code, code.trim()) {
            let _ = ClientOtp::update(&mut row).used_at(Some(now)).await;
            return true;
        }
    }
    false
}

/// `POST /customer/auth/send-otp`
pub async fn send_otp(request: Request) -> (StatusCode, Json<Value>) {
    let payload: SendOtpRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Phone number is required.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    let clean_phone = normalize_bd_phone(&payload.phone);
    if clean_phone.len() < 10 {
        return response_error(
            "Please provide a valid mobile number.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let otp_code = generate_six_digit_otp();
    let purpose = payload.purpose.unwrap_or_else(|| "auth".to_owned());
    let expires_at: laravel::time::Timestamp =
        (laravel::now() + laravel::time::ToSpan::minutes(5)).into();

    if let Err(err) = ClientOtp::create()
        .phone(clean_phone.clone())
        .otp_code(otp_code.clone())
        .purpose(purpose)
        .expires_at(expires_at)
        .await
    {
        tracing::error!(?err, "failed to store otp");
        return response_error(
            "Unable to send verification code.",
            StatusCode::INTERNAL_SERVER_ERROR,
            None,
        );
    }

    let app_env = laravel::config::Env::from_process()
        .get::<String>("APP_ENV")
        .unwrap_or_else(|| "local".to_owned());
    let mut data = json!({
        "phone": clean_phone,
        "expires_in_seconds": 300,
    });
    if matches!(app_env.as_str(), "local" | "testing")
        && let Value::Object(ref mut map) = data
    {
        map.insert("dev_otp".to_owned(), json!(otp_code));
    }

    response_success(data, "Verification code sent successfully.", StatusCode::OK)
}

/// `POST /customer/auth/login-otp`
pub async fn login_otp(request: Request) -> (StatusCode, Json<Value>) {
    let guest_token = request
        .headers()
        .get("x-visitor-id")
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned);

    let payload: LoginOtpRequest = match request.json() {
        Ok(p) => p,
        Err(_) => {
            return response_error("Invalid OTP payload.", StatusCode::UNPROCESSABLE_ENTITY, None);
        }
    };

    if !verify_and_consume_otp(&payload.phone, &payload.otp).await {
        return response_error(
            "Invalid or expired verification code.",
            StatusCode::UNPROCESSABLE_ENTITY,
            None,
        );
    }

    let clean_phone = normalize_bd_phone(&payload.phone);
    let client = match find_client_by_phone(&clean_phone).await {
        Some(existing) => existing,
        None => {
            let suffix = &clean_phone[clean_phone.len().saturating_sub(4)..];
            let name = payload
                .name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| format!("Customer {suffix}"));

            let hashed_pw = match payload.password.as_deref().filter(|p| !p.is_empty()) {
                Some(pw) => laravel::hash::make(pw).await.ok(),
                None => None,
            };

            match Client::create()
                .name(name)
                .phone(Some(clean_phone))
                .phone_verified_at(Some(laravel::now()))
                .password(hashed_pw)
                .r#type("customer".to_owned())
                .balance(0.0)
                .is_active(true)
                .status("approved".to_owned())
                .await
            {
                Ok(c) => c,
                Err(err) => {
                    tracing::error!(?err, "failed to create otp client");
                    return response_error(
                        "Unable to create account.",
                        StatusCode::INTERNAL_SERVER_ERROR,
                        None,
                    );
                }
            }
        }
    };

    if !client.is_active {
        return response_error(
            "Your account is currently inactive. Please contact support.",
            StatusCode::FORBIDDEN,
            None,
        );
    }

    build_auth_response(
        &client,
        guest_token.as_deref(),
        "Logged in successfully.",
        StatusCode::OK,
    )
    .await
}

/// `POST /customer/auth/register-otp`
pub async fn register_otp(request: Request) -> (StatusCode, Json<Value>) {
    login_otp(request).await
}
