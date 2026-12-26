use laravel::testing::prelude::*;

use app::models::{Category, Coupon, Faq, LegalPage, Product};

#[laravel::test]
async fn customer_coupons_wishlist_reviews_questions_and_content_work(app: Application) {
    let cat = Category::create()
        .name("Skincare")
        .slug("skincare")
        .is_active(true)
        .is_header_menu(true)
        .await
        .expect("create category");

    let product = Product::create()
        .name("Hydrating Essence")
        .slug("hydrating-essence")
        .category_id(cat.id)
        .status("active".to_owned())
        .await
        .expect("create product");

    Coupon::create()
        .code("MOHIMA10")
        .title(Some("10% Off".to_owned()))
        .r#type("percentage".to_owned())
        .value(10.0)
        .min_order_amount(500.0)
        .max_discount_amount(Some(300.0))
        .is_active(true)
        .show_in_storefront_banner(true)
        .await
        .expect("create coupon");

    Faq::create()
        .question("Are all products authentic?")
        .answer("Yes, 100% authentic.")
        .is_active(true)
        .sort_order(1)
        .await
        .expect("create faq");

    LegalPage::create()
        .title("Privacy Policy")
        .slug("privacy-policy")
        .content("Privacy content.")
        .is_active(true)
        .await
        .expect("create legal page");

    // 1. Coupon validation
    let coupon_res = app
        .post("/customer/coupons/validate")
        .json(&json!({ "code": "mohima10", "subtotal": 2000.0 }))
        .await;
    coupon_res.assert_ok();
    assert_eq!(coupon_res.json()["resources"]["discount_amount"], 200.0);

    app.get("/customer/coupons/storefront-banners")
        .await
        .assert_ok();

    // 2. Guest Wishlist toggle + authenticated merge
    let toggle_on = app
        .post("/customer/wishlist/toggle")
        .header("X-Visitor-Id", "VISITOR-TEST-1")
        .json(&json!({ "product_id": product.id }))
        .await;
    toggle_on.assert_created();
    assert_eq!(toggle_on.json()["resources"]["in_wishlist"], true);

    let reg = app
        .post("/customer/register")
        .json(&json!({
            "name": "Wishlist User",
            "phone": "01612345678",
            "password": "password123"
        }))
        .await;
    reg.assert_created();
    let token = reg.json()["resources"]["token"].as_str().unwrap().to_owned();

    app.post("/customer/me/wishlist/merge")
        .header("Authorization", &format!("Bearer {token}"))
        .header("X-Visitor-Id", "VISITOR-TEST-1")
        .await
        .assert_ok();

    let wl = app
        .get("/customer/wishlist")
        .header("Authorization", &format!("Bearer {token}"))
        .await;
    wl.assert_ok();
    assert_eq!(wl.json()["resources"].as_array().unwrap().len(), 1);

    // 3. Reviews & Questions
    let rev = app
        .post(&format!("/customer/product/hydrating-essence-{}/reviews", product.id))
        .json(&json!({ "rating": 5, "comment": "Great!" }))
        .await;
    rev.assert_created();
    let rev_id = rev.json()["resources"]["id"].as_u64().unwrap();

    app.post(&format!("/customer/reviews/{rev_id}/helpful"))
        .await
        .assert_ok();

    let q = app
        .post(&format!("/customer/product/hydrating-essence-{}/questions", product.id))
        .json(&json!({ "question": "Is it good for oily skin?" }))
        .await;
    q.assert_created();
    let q_id = q.json()["resources"]["id"].as_u64().unwrap();

    app.post(&format!("/customer/questions/{q_id}/like"))
        .await
        .assert_ok();

    // 4. FAQs, Legal Pages, Newsletter & Sitemaps
    app.get("/customer/faqs").await.assert_ok();
    app.get("/customer/legal-pages/privacy-policy").await.assert_ok();
    app.post("/customer/newsletter/subscribe")
        .json(&json!({ "email": "user@example.com" }))
        .await
        .assert_ok();
    app.get("/customer/sitemap-data/products").await.assert_ok();
}
