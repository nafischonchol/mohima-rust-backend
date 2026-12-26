use laravel::testing::prelude::*;

#[laravel::test]
async fn customer_remaining_routes_and_password_update_work(app: Application) {
    app.get("/customer/filterable-data").await.assert_ok();
    app.get("/customer/seo-settings/indexnow-key")
        .await
        .assert_ok();
    app.post("/customer/visitor/attribution").await.assert_ok();
    app.get("/customer/sitemap-data").await.assert_ok();
    app.get("/customer/sitemap-data/concerns").await.assert_ok();
    app.get("/customer/sitemap-data/skin-types").await.assert_ok();
    app.get("/customer/sitemap-data/combos").await.assert_ok();
    app.get("/customer/meta-feed/1").await.assert_ok();

    let reg = app
        .post("/customer/register")
        .json(&json!({
            "name": "Pass User",
            "phone": "01312345678",
            "password": "oldpassword"
        }))
        .await;
    reg.assert_created();
    let token = reg.json()["resources"]["token"].as_str().unwrap().to_owned();
    let auth = format!("Bearer {token}");

    app.post("/customer/me/profile/password/send-otp")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    app.put("/customer/me/profile/password")
        .header("Authorization", &auth)
        .json(&json!({
            "current_password": "oldpassword",
            "password": "newpassword123"
        }))
        .await
        .assert_ok();

    app.post("/customer/login")
        .json(&json!({
            "login": "01312345678",
            "password": "newpassword123"
        }))
        .await
        .assert_ok();

    app.post("/customer/me/chat/identify-image")
        .header("Authorization", &auth)
        .await
        .assert_ok();
}
