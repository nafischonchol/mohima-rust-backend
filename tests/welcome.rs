use laravel::testing::prelude::*;

#[laravel::test]
async fn the_root_endpoint_returns_standard_json_envelope(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_json(json!({
            "status": "success",
            "success": true,
            "message": "Success",
            "resources": {
                "service": "mohima-rust-api",
                "laravel": laravel::VERSION,
            }
        }));
}

#[laravel::test]
async fn unknown_routes_return_standard_404_json(app: Application) {
    app.get("/non-existent-route")
        .await
        .assert_not_found()
        .assert_json(json!({
            "success": false,
            "message": "Resource not found.",
        }));
}
