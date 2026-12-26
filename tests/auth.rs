use laravel::testing::prelude::*;

use app::http::auth::{TokenActor, constant_time_eq, hash_sanctum_token};
use app::models::PersonalAccessToken;

#[laravel::test]
async fn root_sets_noindex_and_visitor_id_headers(app: Application) {
    let response = app.get("/").await;
    response.assert_ok();

    assert_eq!(
        response.header("x-robots-tag"),
        Some("noindex, nofollow")
    );
    assert!(response.header("x-visitor-id").is_some());
}

#[laravel::test]
async fn sanctum_token_hashing_and_constant_time_check_work(_app: Application) {
    let (id, hash_a) = hash_sanctum_token("42|super-secret-token");
    let (id_none, hash_b) = hash_sanctum_token("super-secret-token");

    assert_eq!(id, Some(42));
    assert_eq!(id_none, None);
    assert_eq!(hash_a.len(), 64);
    assert!(constant_time_eq(&hash_a, &hash_b));
    assert!(!constant_time_eq(&hash_a, "wrong-hash"));
}

#[laravel::test]
async fn personal_access_tokens_table_is_migrated(app: Application) {
    let (_, hashed) = hash_sanctum_token("test-token-123");

    let created = PersonalAccessToken::create()
        .tokenable_type(TokenActor::Admin.tokenable_type())
        .tokenable_id(1)
        .name("test-admin-token")
        .token(hashed.clone())
        .await
        .expect("should create personal access token");

    assert_eq!(created.tokenable_id, 1);
    assert_eq!(created.token, hashed);
    let _ = app;
}
