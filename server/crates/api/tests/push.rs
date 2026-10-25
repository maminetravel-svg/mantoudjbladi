mod common;

use common::{TestApp, json, seed_geo};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn user_with_device(app: &TestApp, phone: &str, token: &str) -> (String, Uuid) {
    let access = app.onboarded(phone, "buyer").await;
    let res = app
        .authed(
            "POST",
            "/v1/devices",
            &access,
            Some(json!({ "platform": "android", "fcm_token": token })),
        )
        .await;
    assert!(res.status().is_success());
    let me = json(app.authed("GET", "/v1/me", &access, None).await).await;
    (access, me["id"].as_str().unwrap().parse().unwrap())
}

async fn notify(app: &TestApp, user: Uuid, kind: &str, payload: serde_json::Value) {
    api::notify::send(&app.db, user, kind, payload)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn pushes_in_the_users_locale_with_deep_link(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let (access, user) = user_with_device(&app, "0550000001", "tok-a").await;
    app.authed("PATCH", "/v1/me", &access, Some(json!({ "locale": "fr" })))
        .await;
    let rid = Uuid::now_v7();
    notify(
        &app,
        user,
        "request_accepted",
        json!({ "request_id": rid, "request_type": "pre_order", "listing_id": Uuid::now_v7() }),
    )
    .await;

    assert_eq!(api::push::dispatch_once(&app.state).await.unwrap(), 1);
    let sent = app.push.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    let (token, msg) = &sent[0];
    assert_eq!(token, "tok-a");
    assert_eq!(msg.title, "Demande acceptée");
    assert_eq!(msg.channel, "requests");
    assert!(
        msg.data
            .contains(&("deep_link".into(), format!("/requests/{rid}")))
    );

    // Already pushed: nothing left.
    assert_eq!(api::push::dispatch_once(&app.state).await.unwrap(), 0);
    // Still in the inbox.
    let inbox = json(app.authed("GET", "/v1/notifications", &access, None).await).await;
    assert_eq!(inbox["items"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn disabled_channel_skips_push(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let (access, user) = user_with_device(&app, "0550000001", "tok-a").await;
    let res = app
        .authed(
            "PATCH",
            "/v1/me",
            &access,
            Some(json!({ "notification_prefs": { "requests": false, "moderation": true, "general": true } })),
        )
        .await;
    assert_eq!(json(res).await["notification_prefs"]["requests"], false);
    notify(
        &app,
        user,
        "request_received",
        json!({ "request_id": Uuid::now_v7() }),
    )
    .await;
    notify(
        &app,
        user,
        "listing_approved",
        json!({ "listing_id": Uuid::now_v7(), "title": "Tomates" }),
    )
    .await;

    assert_eq!(api::push::dispatch_once(&app.state).await.unwrap(), 2);
    let sent = app.push.sent.lock().unwrap().clone();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1.channel, "moderation");
    assert_eq!(sent[0].1.body, "Tomates");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn unregistered_tokens_are_removed(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let (_, user) = user_with_device(&app, "0550000001", "stale").await;
    app.push.unregistered.lock().unwrap().push("stale".into());
    notify(
        &app,
        user,
        "review_received",
        json!({ "review_id": Uuid::now_v7() }),
    )
    .await;
    api::push::dispatch_once(&app.state).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM devices")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn duplicates_within_a_minute_collapse(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let (_, user) = user_with_device(&app, "0550000001", "tok-a").await;
    let payload = json!({ "mandate_id": Uuid::now_v7() });
    notify(&app, user, "mandate_requested", payload.clone()).await;
    api::push::dispatch_once(&app.state).await.unwrap();
    notify(&app, user, "mandate_requested", payload).await;
    api::push::dispatch_once(&app.state).await.unwrap();
    assert_eq!(app.push.sent.lock().unwrap().len(), 1);
}

#[test]
fn arabic_is_the_default_rendering() {
    let (t, _) = api::push::render("mandate_accepted", &json!({}), "ar");
    assert_eq!(t, "تم قبول الوكالة");
    assert_eq!(api::push::channel("listing_rejected"), "moderation");
    assert_eq!(api::push::channel("app_update_available"), "general");
}
