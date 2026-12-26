use laravel::testing::prelude::*;

use app::models::{BlogPost, Category, Product, ProductVariant};

#[laravel::test]
async fn customer_extras_related_landing_chat_and_metafeed_work(app: Application) {
    let cat = Category::create()
        .name("Sun Care")
        .slug("sun-care")
        .is_active(true)
        .is_header_menu(true)
        .await
        .expect("create category");

    let p1 = Product::create()
        .name("Relief Sun SPF50")
        .slug("relief-sun")
        .category_id(cat.id)
        .status("active".to_owned())
        .await
        .expect("create p1");

    ProductVariant::create()
        .product_id(p1.id)
        .sku("BOJ-SUN-50")
        .price(1350.0)
        .stock(10)
        .is_active(true)
        .await
        .expect("create v1");

    let p2 = Product::create()
        .name("Aloe Soothing Sun")
        .slug("aloe-sun")
        .category_id(cat.id)
        .status("active".to_owned())
        .await
        .expect("create p2");

    // 1. Category landing, catalog resolve, related, cross-links, meta-feed
    app.get("/customer/category-landing/sun-care")
        .await
        .assert_ok();

    let resolved = app.get("/customer/catalog/resolve?slug1=sun-care").await;
    resolved.assert_ok();
    assert_eq!(resolved.json()["resources"]["type"], "category");
    assert_eq!(
        resolved.json()["resources"]["products"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let rel = app
        .get(&format!("/customer/product/relief-sun-{}/related", p1.id))
        .await;
    rel.assert_ok();
    assert_eq!(rel.json()["resources"].as_array().unwrap().len(), 1);
    assert_eq!(rel.json()["resources"][0]["id"], p2.id);

    app.get(&format!("/customer/product/relief-sun-{}/cross-links", p1.id))
        .await
        .assert_ok();
    app.get("/customer/meta-feed").await.assert_ok();
    app.get("/customer/auth/social/providers").await.assert_ok();

    // 2. Search click & trending
    app.post("/customer/search-logs/click")
        .json(&json!({ "keyword": "sunscreen" }))
        .await
        .assert_ok();
    let trending = app.get("/customer/search/trending").await;
    trending.assert_ok();
    assert_eq!(trending.json()["resources"][0], "sunscreen");

    // 3. Blog comments
    BlogPost::create()
        .title("Sunscreen Guide")
        .slug("sunscreen-guide")
        .is_featured(false)
        .status("published".to_owned())
        .await
        .expect("create blog");

    app.post("/customer/blogs/sunscreen-guide/comments")
        .json(&json!({ "comment": "Very helpful!" }))
        .await
        .assert_created();
    app.get("/customer/blogs/sunscreen-guide/comments")
        .await
        .assert_ok();

    // 4. Customer Chat
    let reg = app
        .post("/customer/register")
        .json(&json!({
            "name": "Chat User",
            "phone": "01412345678",
            "password": "password123"
        }))
        .await;
    reg.assert_created();
    let token = reg.json()["resources"]["token"].as_str().unwrap().to_owned();
    let auth = format!("Bearer {token}");

    app.get("/customer/me/chat/conversation")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    app.post("/customer/me/chat/send")
        .header("Authorization", &auth)
        .json(&json!({ "message": "Hi, is Relief Sun in stock?" }))
        .await
        .assert_created();

    let msgs = app
        .get("/customer/me/chat/messages")
        .header("Authorization", &auth)
        .await;
    msgs.assert_ok();
    assert_eq!(msgs.json()["resources"].as_array().unwrap().len(), 1);
}
