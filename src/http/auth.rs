use laravel::db::col;
use laravel::http::{HeaderMap, StatusCode};
use laravel::prelude::*;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::http::responses::response_error;
use crate::models::PersonalAccessToken;
use ulid::Ulid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenActor {
    Admin,
    Client,
}

impl TokenActor {
    pub const fn tokenable_type(self) -> &'static str {
        match self {
            Self::Admin => r"App\Models\Admin",
            Self::Client => r"App\Models\Client",
        }
    }

    pub const fn unauthorized_message(self) -> &'static str {
        match self {
            Self::Admin => "Unauthorized. Admin access required.",
            Self::Client => "Unauthorized. Customer access required.",
        }
    }

    pub const fn inactive_message(self) -> &'static str {
        match self {
            Self::Admin => "Admin account is inactive.",
            Self::Client => "Customer account is inactive.",
        }
    }

    pub fn from_tokenable_type(value: &str) -> Option<Self> {
        match value {
            r"App\Models\Admin" => Some(Self::Admin),
            r"App\Models\Client" => Some(Self::Client),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuthenticatedToken {
    pub id: u64,
    pub actor: TokenActor,
    pub tokenable_id: u64,
    pub abilities: Option<String>,
}

/// Hash a Sanctum-style plain-text token (`<id>|<secret>` or `<secret>`) with SHA-256 hex.
pub fn hash_sanctum_token(plain_text_token: &str) -> (Option<u64>, String) {
    let (token_id, secret) = match plain_text_token.split_once('|') {
        Some((id_str, secret)) => (id_str.parse::<u64>().ok(), secret),
        None => (None, plain_text_token),
    };

    let digest = Sha256::digest(secret.as_bytes());
    (token_id, hex::encode(digest))
}

/// Constant-time string comparison to prevent timing side-channel attacks.
pub fn constant_time_eq(a: &str, b: &str) -> bool {
    a.as_bytes().ct_eq(b.as_bytes()).into()
}

/// Extract the Bearer token from the `Authorization` header.
pub fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get("authorization")?.to_str().ok()?;
    let token = value.strip_prefix("Bearer ")?;
    let trimmed = token.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// Verify a Sanctum-style Bearer token against `personal_access_tokens`.
pub async fn authenticate_bearer_token(
    headers: &HeaderMap,
) -> Result<AuthenticatedToken, (StatusCode, Json<serde_json::Value>)> {
    let plain = extract_bearer_token(headers)
        .ok_or_else(|| response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None))?;

    let (maybe_id, hashed) = hash_sanctum_token(plain);

    let record = match maybe_id {
        Some(id) => PersonalAccessToken::find(id).await.ok().flatten(),
        None => PersonalAccessToken::query()
            .filter(col("token").eq(hashed.as_str()))
            .first()
            .await
            .ok()
            .flatten(),
    };

    let token_row = record
        .filter(|row| constant_time_eq(&row.token, &hashed))
        .ok_or_else(|| response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None))?;

    if let Some(expires_at) = token_row.expires_at
        && expires_at <= laravel::now().into()
    {
        return Err(response_error(
            "Unauthenticated.",
            StatusCode::UNAUTHORIZED,
            None,
        ));
    }

    let actor = TokenActor::from_tokenable_type(&token_row.tokenable_type).ok_or_else(|| {
        response_error("Unauthenticated.", StatusCode::UNAUTHORIZED, None)
    })?;

    let token_id = token_row.id;
    let abilities = token_row.abilities.clone();
    let tokenable_id = token_row.tokenable_id;

    // Touch `last_used_at` asynchronously after auth succeeds without blocking the request.
    tokio::spawn(async move {
        let mut row = token_row;
        let _ = PersonalAccessToken::update(&mut row)
            .last_used_at(Some(laravel::now()))
            .await;
    });

    Ok(AuthenticatedToken {
        id: token_id,
        actor,
        tokenable_id,
        abilities,
    })
}

/// Extract the verified actor ID set by `verify_actor_token` middleware.
pub fn authenticated_actor_id(headers: &HeaderMap) -> Option<u64> {
    headers
        .get("x-auth-actor-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
}

/// Issue a Sanctum-compatible personal access token (`<id>|<secret>`) backed by SHA-256.
pub async fn issue_sanctum_token(
    actor: TokenActor,
    tokenable_id: u64,
    name: &str,
) -> laravel::Result<String> {
    let secret = format!("{}{}", Ulid::generate(), Ulid::generate());
    let (_, hashed) = hash_sanctum_token(&secret);

    let row = PersonalAccessToken::create()
        .tokenable_type(actor.tokenable_type())
        .tokenable_id(tokenable_id)
        .name(name)
        .token(hashed)
        .await?;

    Ok(format!("{}|{}", row.id, secret))
}
