use laravel::testing::prelude::*;

use app::models::Admin;
use app::services::courier::{CourierProvider, DeliveryStats, ParcelStatus};

#[laravel::test]
async fn local_bd_courier_status_mapper_and_stats_work(_app: Application) {
    assert_eq!(
        ParcelStatus::map(CourierProvider::Steadfast, Some("delivered_approval_pending")),
        ParcelStatus::InTransit
    );
    assert_eq!(
        ParcelStatus::map(CourierProvider::Pathao, Some("Delivered")),
        ParcelStatus::Delivered
    );
    assert_eq!(
        ParcelStatus::map(CourierProvider::Steadfast, Some("return_in_transit")),
        ParcelStatus::Returned
    );

    let stats = DeliveryStats::calculate(10, 8, 2);
    assert_eq!(stats.success_rate, 80.0);
}

#[laravel::test]
async fn admin_courier_providers_and_webhook_endpoints_work(app: Application) {
    let hashed = laravel::hash::make("courier-pass")
        .await
        .expect("hash");

    Admin::create()
        .name("Courier Admin")
        .email("courier@mohima.skin")
        .password(hashed)
        .is_active(true)
        .await
        .expect("create admin");

    let login = app
        .post("/admin/login")
        .json(&json!({ "email": "courier@mohima.skin", "password": "courier-pass" }))
        .await;
    login.assert_ok();
    let token = login.json()["resources"]["token"]
        .as_str()
        .unwrap()
        .to_owned();

    let providers = app
        .get("/admin/courier/providers")
        .header("Authorization", &format!("Bearer {token}"))
        .await;
    providers.assert_ok();
    assert_eq!(providers.json()["resources"].as_array().unwrap().len(), 5);

    let wh = app
        .post("/webhooks/courier/steadfast")
        .json(&json!({ "status": "delivered" }))
        .await;
    wh.assert_ok();
    assert_eq!(wh.json()["resources"]["mapped_status"], "delivered");
}
