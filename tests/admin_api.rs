use laravel::testing::prelude::*;

use app::models::Admin;

#[laravel::test]
async fn admin_login_role_isolation_dashboard_and_resources_work(app: Application) {
    let hashed = laravel::hash::make("admin-secret")
        .await
        .expect("hash admin password");

    Admin::create()
        .name("Super Admin")
        .email("admin@mohima.skin")
        .password(hashed)
        .is_active(true)
        .await
        .expect("create admin");

    // 1. Unauthenticated /admin/dashboard -> 401
    app.get("/admin/dashboard")
        .await
        .assert_status(401)
        .assert_json(json!({
            "success": false,
            "message": "Unauthenticated."
        }));

    // 2. Customer token cannot access /admin/dashboard -> 403
    let cust_reg = app
        .post("/customer/register")
        .json(&json!({
            "name": "Regular Customer",
            "phone": "01912345678",
            "password": "password123"
        }))
        .await;
    cust_reg.assert_created();
    let cust_token = cust_reg.json()["resources"]["token"]
        .as_str()
        .unwrap()
        .to_owned();

    app.get("/admin/dashboard")
        .header("Authorization", &format!("Bearer {cust_token}"))
        .await
        .assert_status(403)
        .assert_json(json!({
            "success": false,
            "message": "Unauthorized. Admin access required."
        }));

    // 3. Admin login
    let login = app
        .post("/admin/login")
        .json(&json!({
            "email": "admin@mohima.skin",
            "password": "admin-secret"
        }))
        .await;
    login.assert_ok();
    let admin_token = login.json()["resources"]["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let admin_auth = format!("Bearer {admin_token}");

    // 4. Create brand and category via Admin API
    app.post("/admin/brands")
        .header("Authorization", &admin_auth)
        .json(&json!({
            "name": "Anua",
            "slug": "anua"
        }))
        .await
        .assert_created();

    app.post("/admin/categories")
        .header("Authorization", &admin_auth)
        .json(&json!({
            "name": "Toners",
            "slug": "toners",
            "is_header_menu": true
        }))
        .await
        .assert_created();

    // 5. Dashboard summary reflects created data
    let dash = app
        .get("/admin/dashboard")
        .header("Authorization", &admin_auth)
        .await;
    dash.assert_ok();
    let dash_body = dash.json();
    assert_eq!(dash_body["resources"]["total_brands"], 1);
    assert_eq!(dash_body["resources"]["total_categories"], 1);
    assert_eq!(dash_body["resources"]["total_clients"], 1);

    // 6. Admin Products, Banners, and Coupons CRUD
    let prod = app
        .post("/admin/products")
        .header("Authorization", &admin_auth)
        .json(&json!({
            "name": "Rice Toner",
            "slug": "rice-toner",
            "category_id": 1,
            "brand_id": 1,
            "price": 1650.0,
            "stock": 15
        }))
        .await;
    prod.assert_created();
    let prod_id = prod.json()["resources"]["id"].as_u64().unwrap();

    app.get(&format!("/admin/products/{prod_id}"))
        .header("Authorization", &admin_auth)
        .await
        .assert_ok();

    app.post("/admin/banners")
        .header("Authorization", &admin_auth)
        .json(&json!({
            "type": "hero",
            "title": "Summer Sale"
        }))
        .await
        .assert_created();

    app.post("/admin/coupons")
        .header("Authorization", &admin_auth)
        .json(&json!({
            "code": "SAVE50",
            "value": 50.0
        }))
        .await
        .assert_created();
}
