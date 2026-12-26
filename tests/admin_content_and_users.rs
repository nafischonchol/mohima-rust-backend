use laravel::testing::prelude::*;

use app::models::Admin;

#[laravel::test]
async fn admin_users_content_and_catalog_crud_work(app: Application) {
    let hashed = laravel::hash::make("admin-pass")
        .await
        .expect("hash password");

    Admin::create()
        .name("Root Admin")
        .email("root@mohima.skin")
        .password(hashed)
        .is_active(true)
        .await
        .expect("create root admin");

    let login = app
        .post("/admin/login")
        .json(&json!({ "email": "root@mohima.skin", "password": "admin-pass" }))
        .await;
    login.assert_ok();
    let token = login.json()["resources"]["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let auth = format!("Bearer {token}");

    // 1. Admin Users CRUD
    let user_res = app
        .post("/admin/users")
        .header("Authorization", &auth)
        .json(&json!({
            "name": "Staff Admin",
            "email": "staff@mohima.skin",
            "password": "staff-password"
        }))
        .await;
    user_res.assert_created();
    let staff_id = user_res.json()["resources"]["id"].as_u64().unwrap();

    app.get("/admin/users")
        .header("Authorization", &auth)
        .await
        .assert_ok();

    app.delete(&format!("/admin/users/{staff_id}"))
        .header("Authorization", &auth)
        .await
        .assert_ok();

    // 2. Skin Concerns, Skin Types, FAQs, Legal Pages
    app.post("/admin/skin-concerns")
        .header("Authorization", &auth)
        .json(&json!({ "name": "Redness", "slug": "redness" }))
        .await
        .assert_created();

    app.post("/admin/skin-types")
        .header("Authorization", &auth)
        .json(&json!({ "name": "Dry", "slug": "dry" }))
        .await
        .assert_created();

    app.post("/admin/faqs")
        .header("Authorization", &auth)
        .json(&json!({ "question": "Delivery time?", "answer": "24-72 hours." }))
        .await
        .assert_created();

    app.post("/admin/legal-pages")
        .header("Authorization", &auth)
        .json(&json!({ "title": "Terms", "slug": "terms", "content": "Terms text." }))
        .await
        .assert_created();

    // 3. Blogs & Combos
    let bc = app
        .post("/admin/blog-categories")
        .header("Authorization", &auth)
        .json(&json!({ "name": "Tips", "slug": "tips" }))
        .await;
    bc.assert_created();
    let bc_id = bc.json()["resources"]["id"].as_u64().unwrap();

    app.post("/admin/blogs")
        .header("Authorization", &auth)
        .json(&json!({
            "blog_category_id": bc_id,
            "title": "Routine 101",
            "slug": "routine-101"
        }))
        .await
        .assert_created();

    app.post("/admin/combos")
        .header("Authorization", &auth)
        .json(&json!({
            "title": "Acne Kit",
            "slug": "acne-kit",
            "price": 2400.0
        }))
        .await
        .assert_created();
}
