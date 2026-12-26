use laravel::testing::prelude::*;

use app::models::{BlogCategory, BlogPost, Combo};

#[laravel::test]
async fn customer_otp_blogs_and_combos_work(app: Application) {
    // 1. Send OTP & login with dev_otp
    let send = app
        .post("/customer/auth/send-otp")
        .json(&json!({ "phone": "01512345678" }))
        .await;
    send.assert_ok();
    let dev_otp = send.json()["resources"]["dev_otp"]
        .as_str()
        .expect("dev_otp present in testing env")
        .to_owned();

    let login = app
        .post("/customer/auth/login-otp")
        .json(&json!({
            "phone": "01512345678",
            "otp": dev_otp,
            "name": "OTP Customer"
        }))
        .await;
    login.assert_ok();
    assert_eq!(login.json()["resources"]["client"]["name"], "OTP Customer");

    // 2. Reusing same OTP fails
    app.post("/customer/auth/login-otp")
        .json(&json!({
            "phone": "01512345678",
            "otp": dev_otp
        }))
        .await
        .assert_status(422);

    // 3. Blogs & Combos
    let bcat = BlogCategory::create()
        .name("Guides")
        .slug("guides")
        .is_active(true)
        .await
        .expect("create blog category");

    let post = BlogPost::create()
        .blog_category_id(Some(bcat.id))
        .title("How to Layer Serums")
        .slug("how-to-layer-serums")
        .is_featured(true)
        .status("published".to_owned())
        .await
        .expect("create blog post");

    let combo = Combo::create()
        .title("Glass Skin Routine")
        .slug("glass-skin-routine")
        .price(2990.0)
        .is_featured(true)
        .is_active(true)
        .await
        .expect("create combo");

    app.get("/customer/blogs").await.assert_ok();
    app.get("/customer/blogs/featured").await.assert_ok();
    app.get("/customer/blogs/how-to-layer-serums")
        .await
        .assert_ok();
    app.get(&format!("/customer/blogs/how-to-layer-serums-{}", post.id))
        .await
        .assert_ok();

    app.get("/customer/combos").await.assert_ok();
    app.get("/customer/combos/featured").await.assert_ok();
    app.get(&format!("/customer/combos/glass-skin-routine-{}", combo.id))
        .await
        .assert_ok();
}
