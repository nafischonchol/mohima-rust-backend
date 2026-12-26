use laravel::testing::prelude::*;

use app::models::{Admin, ChatConversation};

#[laravel::test]
async fn admin_remaining_settings_chat_and_lists_work(app: Application) {
    let hashed = laravel::hash::make("rem-pass").await.expect("hash");
    Admin::create()
        .name("Rem Admin")
        .email("rem@mohima.skin")
        .password(hashed)
        .is_active(true)
        .await
        .expect("create admin");

    let login = app
        .post("/admin/login")
        .json(&json!({ "email": "rem@mohima.skin", "password": "rem-pass" }))
        .await;
    login.assert_ok();
    let auth = format!(
        "Bearer {}",
        login.json()["resources"]["token"].as_str().unwrap()
    );

    app.get("/admin/banner-types")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    app.post("/admin/storefront-settings")
        .header("Authorization", &auth)
        .json(&json!({ "cod_enabled": true }))
        .await
        .assert_ok();

    app.get("/admin/storefront-settings")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    app.get("/admin/customers")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    app.get("/admin/carts")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    let conv = ChatConversation::create()
        .channel("web".to_owned())
        .status("open".to_owned())
        .await
        .expect("create conversation");

    app.post(&format!("/admin/live-chat/conversations/{}/reply", conv.id))
        .header("Authorization", &auth)
        .json(&json!({ "message": "Hello from support!" }))
        .await
        .assert_created();

    let msgs = app
        .get(&format!("/admin/live-chat/conversations/{}/messages", conv.id))
        .header("Authorization", &auth)
        .await;
    msgs.assert_ok();
    assert_eq!(msgs.json()["resources"].as_array().unwrap().len(), 1);
}
