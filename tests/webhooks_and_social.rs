use laravel::testing::prelude::*;

#[laravel::test]
async fn meta_webhooks_verify_challenge_and_accept_events(app: Application) {
    let challenge = app
        .get("/webhooks/facebook?hub.mode=subscribe&hub.challenge=123456")
        .await;
    challenge.assert_ok();
    assert_eq!(challenge.text(), "123456");

    let wa_challenge = app
        .get("/webhooks/whatsapp?hub.mode=subscribe&hub.challenge=wa999")
        .await;
    wa_challenge.assert_ok();
    assert_eq!(wa_challenge.text(), "wa999");

    let event = app
        .post("/webhooks/facebook")
        .json(&json!({ "entry": [] }))
        .await;
    event.assert_ok();
    assert_eq!(event.text(), "EVENT_RECEIVED");
}

#[laravel::test]
async fn social_callbacks_validate_state(app: Application) {
    app.get("/social/tiktok/callback")
        .await
        .assert_status(400);

    let ok_cb = app
        .get("/social/youtube/callback?state=abc123&code=xyz")
        .await;
    ok_cb.assert_ok();
    assert_eq!(ok_cb.json()["resources"]["provider"], "youtube");
}
