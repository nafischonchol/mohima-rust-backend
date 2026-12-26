use laravel::testing::prelude::*;

#[laravel::test]
async fn customer_can_register_login_and_manage_profile_and_addresses(app: Application) {
    // 1. Register a new customer
    let reg = app
        .post("/customer/register")
        .json(&json!({
            "name": "Nafis Ahmed",
            "phone": "+8801712345678",
            "password": "secret123"
        }))
        .await;
    reg.assert_created();

    let reg_body: serde_json::Value = reg.json();
    assert_eq!(reg_body["status"], "success");
    assert_eq!(reg_body["success"], true);
    assert_eq!(reg_body["resources"]["client"]["phone"], "01712345678");
    let token = reg_body["resources"]["token"]
        .as_str()
        .expect("token should be present")
        .to_owned();

    // 2. Duplicate registration is rejected with 422
    let dup = app
        .post("/customer/register")
        .json(&json!({
            "name": "Duplicate",
            "phone": "01712345678",
            "password": "secret123"
        }))
        .await;
    dup.assert_status(422);

    // 3. Login with normalized phone
    let login = app
        .post("/customer/login")
        .json(&json!({
            "login": "01712345678",
            "password": "secret123"
        }))
        .await;
    login.assert_ok();

    // 4. Unauthenticated /customer/me/profile returns 401
    app.get("/customer/me/profile")
        .await
        .assert_status(401)
        .assert_json(json!({
            "success": false,
            "message": "Unauthenticated."
        }));

    // 5. Authenticated profile fetch & update
    let auth_header = format!("Bearer {token}");
    let profile = app
        .get("/customer/me/profile")
        .header("Authorization", &auth_header)
        .await;
    profile.assert_ok();

    let updated_profile = app
        .put("/customer/me/profile")
        .header("Authorization", &auth_header)
        .json(&json!({
            "name": "Nafis Updated",
            "address": "Dhaka, Bangladesh"
        }))
        .await;
    updated_profile.assert_ok();
    let updated_body: serde_json::Value = updated_profile.json();
    assert_eq!(updated_body["resources"]["name"], "Nafis Updated");
    assert_eq!(updated_body["resources"]["address"], "Dhaka, Bangladesh");

    // 6. Address CRUD & set-default
    let addr1 = app
        .post("/customer/me/addresses")
        .header("Authorization", &auth_header)
        .json(&json!({
            "name": "Home",
            "phone": "01712345678",
            "address": "House 10, Road 2",
            "city": "Dhaka",
            "is_default": true
        }))
        .await;
    addr1.assert_created();
    let addr1_id = addr1.json()["resources"]["id"]
        .as_u64()
        .expect("address id");

    let addr2 = app
        .post("/customer/me/addresses")
        .header("Authorization", &auth_header)
        .json(&json!({
            "name": "Office",
            "phone": "01712345678",
            "address": "Banani",
            "city": "Dhaka",
            "label": "OFFICE",
            "is_default": false
        }))
        .await;
    addr2.assert_created();
    let addr2_id = addr2.json()["resources"]["id"]
        .as_u64()
        .expect("address 2 id");

    app.put(&format!("/customer/me/addresses/{addr2_id}/set-default"))
        .header("Authorization", &auth_header)
        .await
        .assert_ok();

    app.delete(&format!("/customer/me/addresses/{addr1_id}"))
        .header("Authorization", &auth_header)
        .await
        .assert_ok();
}
