use laravel::testing::prelude::*;

use app::models::{Admin, Category, Product, ProductVariant};

#[laravel::test]
async fn admin_inventory_accounting_metadata_and_settings_work(app: Application) {
    let hashed = laravel::hash::make("ops-pass").await.expect("hash");
    Admin::create()
        .name("Ops Admin")
        .email("ops@mohima.skin")
        .password(hashed)
        .is_active(true)
        .await
        .expect("create admin");

    let login = app
        .post("/admin/login")
        .json(&json!({ "email": "ops@mohima.skin", "password": "ops-pass" }))
        .await;
    login.assert_ok();
    let auth = format!(
        "Bearer {}",
        login.json()["resources"]["token"].as_str().unwrap()
    );

    // 1. Metadata: Ingredients, Attributes, Units
    app.post("/admin/ingredients")
        .header("Authorization", &auth)
        .json(&json!({ "name": "Niacinamide", "slug": "niacinamide" }))
        .await
        .assert_created();

    app.post("/admin/attributes")
        .header("Authorization", &auth)
        .json(&json!({
            "name": "Size",
            "slug": "size",
            "values": ["30ml", "50ml", "100ml"]
        }))
        .await
        .assert_created();

    let attr_vals = app.get("/customer/attributes/size/values").await;
    attr_vals.assert_ok();
    assert_eq!(attr_vals.json()["resources"].as_array().unwrap().len(), 3);

    app.post("/admin/units")
        .header("Authorization", &auth)
        .json(&json!({ "name": "Milliliter", "short_name": "ml" }))
        .await
        .assert_created();

    // 2. Accounts & Add Funds
    let acc = app
        .post("/admin/accounts")
        .header("Authorization", &auth)
        .json(&json!({ "name": "Main Cash", "balance": 1000.0 }))
        .await;
    acc.assert_created();
    let acc_id = acc.json()["resources"]["id"].as_u64().unwrap();

    let funded = app
        .post(&format!("/admin/accounts/{acc_id}/add-funds"))
        .header("Authorization", &auth)
        .json(&json!({ "amount": 500.0, "reference": "DEP-1" }))
        .await;
    funded.assert_ok();
    assert_eq!(funded.json()["resources"]["balance"], 1500.0);

    app.get("/admin/accounts/transactions")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    // 3. Purchases & Adjustments update ProductVariant stock
    let cat = Category::create()
        .name("Essence")
        .slug("essence")
        .is_active(true)
        .is_header_menu(false)
        .await
        .expect("cat");
    let prod = Product::create()
        .name("Snail Essence")
        .slug("snail-essence")
        .category_id(cat.id)
        .status("active".to_owned())
        .await
        .expect("prod");
    let variant = ProductVariant::create()
        .product_id(prod.id)
        .sku("SNAIL-100")
        .price(1500.0)
        .stock(10)
        .is_active(true)
        .await
        .expect("variant");

    app.post("/admin/purchases")
        .header("Authorization", &auth)
        .json(&json!({
            "supplier_name": "Korea Direct",
            "items": [{ "product_variant_id": variant.id, "quantity": 5, "unit_cost": 900.0 }]
        }))
        .await
        .assert_created();

    app.post("/admin/adjustments")
        .header("Authorization", &auth)
        .json(&json!({
            "product_variant_id": variant.id,
            "type": "subtraction",
            "quantity": 2,
            "reason": "Damaged unit"
        }))
        .await
        .assert_created();

    let after_variant = ProductVariant::find(variant.id).await.unwrap().unwrap();
    assert_eq!(after_variant.stock, 13);

    // 4. Payments & Settings
    app.post("/admin/customer-payments")
        .header("Authorization", &auth)
        .json(&json!({ "amount": 500.0, "method": "bkash" }))
        .await
        .assert_created();

    app.post("/admin/settings/shipping-settings")
        .header("Authorization", &auth)
        .json(&json!({ "inside_dhaka": 60, "outside_dhaka": 120 }))
        .await
        .assert_ok();

    let cfg = app
        .get("/admin/settings/shipping-settings")
        .header("Authorization", &auth)
        .await;
    cfg.assert_ok();
    assert_eq!(cfg.json()["resources"]["inside_dhaka"], 60);
}
