use laravel::testing::prelude::*;

use app::models::{Category, Product, ProductVariant};

#[laravel::test]
async fn customer_cart_and_order_checkout_flow_works(app: Application) {
    let cat = Category::create()
        .name("Moisturizers")
        .slug("moisturizers")
        .is_active(true)
        .is_header_menu(false)
        .await
        .expect("create category");

    let product = Product::create()
        .name("Snail 92 All In One Cream")
        .slug("snail-92-cream")
        .category_id(cat.id)
        .status("active".to_owned())
        .await
        .expect("create product");

    let variant = ProductVariant::create()
        .product_id(product.id)
        .sku("COSRX-SNAIL-100G")
        .price(1800.0)
        .discount_price(Some(1500.0))
        .stock(5)
        .is_active(true)
        .await
        .expect("create variant");

    // 1. Register & get auth token
    let reg = app
        .post("/customer/register")
        .json(&json!({
            "name": "Ayesha",
            "phone": "01812345678",
            "password": "password123"
        }))
        .await;
    reg.assert_created();
    let token = reg.json()["resources"]["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let auth_header = format!("Bearer {token}");

    // 2. Exceeding stock is rejected
    app.post("/customer/cart")
        .header("Authorization", &auth_header)
        .json(&json!({
            "product_variant_id": variant.id,
            "quantity": 10
        }))
        .await
        .assert_status(422);

    // 3. Add 2 items to cart
    let add = app
        .post("/customer/cart")
        .header("Authorization", &auth_header)
        .json(&json!({
            "product_variant_id": variant.id,
            "quantity": 2
        }))
        .await;
    add.assert_created();

    // 4. Inspect cart summary (uses discount price 1500 * 2 = 3000)
    let cart = app
        .get("/customer/cart")
        .header("Authorization", &auth_header)
        .await;
    cart.assert_ok();
    let cart_body = cart.json();
    assert_eq!(cart_body["summary"]["subtotal"], 3000.0);
    assert_eq!(cart_body["summary"]["total_items"], 2);

    // 5. Place order from cart with 60 delivery charge
    let order_res = app
        .post("/customer/orders")
        .header("Authorization", &auth_header)
        .json(&json!({
            "name": "Ayesha",
            "phone": "01812345678",
            "address": "Dhanmondi, Dhaka",
            "delivery_charge": 60.0
        }))
        .await;
    order_res.assert_created();
    let order_body = order_res.json();
    assert_eq!(order_body["resources"]["total_amount"], 3000.0);
    assert_eq!(order_body["resources"]["grand_total"], 3060.0);
    let order_id = order_body["resources"]["id"]
        .as_u64()
        .expect("order id");

    // 6. Cart should now be empty & stock decremented (5 - 2 = 3)
    let empty_cart = app
        .get("/customer/cart")
        .header("Authorization", &auth_header)
        .await;
    empty_cart.assert_ok();
    assert_eq!(empty_cart.json()["summary"]["total_items"], 0);

    let updated_variant = ProductVariant::find(variant.id)
        .await
        .unwrap()
        .expect("variant exists");
    assert_eq!(updated_variant.stock, 3);

    // 7. Customer can view order history & single order detail
    let history = app
        .get("/customer/me/orders")
        .header("Authorization", &auth_header)
        .await;
    history.assert_ok();
    assert_eq!(history.json()["pagination"]["total"], 1);

    let detail = app
        .get(&format!("/customer/me/orders/{order_id}"))
        .header("Authorization", &auth_header)
        .await;
    detail.assert_ok();
    assert_eq!(detail.json()["resources"]["items"].as_array().unwrap().len(), 1);
}
