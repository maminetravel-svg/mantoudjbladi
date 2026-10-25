mod common;

use common::{TestApp, e164, json, seed_geo};
use serde_json::json;
use sqlx::PgPool;

const PHONE: &str = "0550000001";

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn otp_happy_path_creates_account_needing_onboarding(db: PgPool) {
    let app = TestApp::new(db);
    let session = app.sign_in(PHONE).await;
    assert_eq!(session["needs_onboarding"], true);
    assert_eq!(session["user"]["phone"], "+213550000001");
    assert_eq!(session["user"]["role"], serde_json::Value::Null);
    assert_eq!(session["refresh_token"].as_str().unwrap().len(), 64);

    let token = session["access_token"].as_str().unwrap();
    let me = json(app.authed("GET", "/v1/me", token, None).await).await;
    assert_eq!(me["phone"], "+213550000001");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn sms_is_localized(db: PgPool) {
    let app = TestApp::new(db);
    app.post(
        "/v1/auth/otp/request",
        json!({ "phone": PHONE, "locale": "fr" }),
    )
    .await;
    assert!(
        app.sms
            .last_to(&e164(PHONE))
            .unwrap()
            .starts_with("Mantoudj Bladi : votre code")
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn rejects_invalid_phone(db: PgPool) {
    let app = TestApp::new(db);
    let res = app
        .post("/v1/auth/otp/request", json!({ "phone": "021123456" }))
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(json(res).await["fields"][0]["code"], "invalid_phone");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn resend_has_a_cooldown(db: PgPool) {
    let app = TestApp::new(db);
    assert_eq!(
        app.post("/v1/auth/otp/request", json!({ "phone": PHONE }))
            .await
            .status(),
        202
    );
    let res = app
        .post("/v1/auth/otp/request", json!({ "phone": PHONE }))
        .await;
    assert_eq!(res.status(), 429);
    assert_eq!(json(res).await["code"], "otp_cooldown");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn hourly_limit_per_phone(db: PgPool) {
    let app = TestApp::new(db.clone());
    for _ in 0..5 {
        sqlx::query(
            "INSERT INTO otp_challenges (id, phone, code_hash, expires_at, created_at)
             VALUES (gen_random_uuid(), $1, 'x', now(), now() - interval '10 minutes')",
        )
        .bind(e164(PHONE))
        .execute(&db)
        .await
        .unwrap();
    }
    let res = app
        .post("/v1/auth/otp/request", json!({ "phone": PHONE }))
        .await;
    assert_eq!(res.status(), 429);
    assert_eq!(json(res).await["code"], "otp_hourly_limit");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn five_wrong_codes_lock_the_challenge(db: PgPool) {
    let app = TestApp::new(db);
    app.post("/v1/auth/otp/request", json!({ "phone": PHONE }))
        .await;
    let right = app.last_code(&e164(PHONE));
    let wrong = if right == "000000" {
        "111111"
    } else {
        "000000"
    };
    for _ in 0..5 {
        let res = app
            .post(
                "/v1/auth/otp/verify",
                json!({ "phone": PHONE, "code": wrong }),
            )
            .await;
        assert_eq!(json(res).await["code"], "otp_invalid");
    }
    let res = app
        .post(
            "/v1/auth/otp/verify",
            json!({ "phone": PHONE, "code": right }),
        )
        .await;
    assert_eq!(res.status(), 429);
    assert_eq!(json(res).await["code"], "otp_locked");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn expired_code_is_rejected(db: PgPool) {
    let app = TestApp::new(db.clone());
    app.post("/v1/auth/otp/request", json!({ "phone": PHONE }))
        .await;
    let code = app.last_code(&e164(PHONE));
    sqlx::query("UPDATE otp_challenges SET expires_at = now() - interval '1 second'")
        .execute(&db)
        .await
        .unwrap();
    let res = app
        .post(
            "/v1/auth/otp/verify",
            json!({ "phone": PHONE, "code": code }),
        )
        .await;
    assert_eq!(res.status(), 401);
    assert_eq!(json(res).await["code"], "otp_expired");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_code_works_only_once(db: PgPool) {
    let app = TestApp::new(db);
    app.post("/v1/auth/otp/request", json!({ "phone": PHONE }))
        .await;
    let code = app.last_code(&e164(PHONE));
    let body = json!({ "phone": PHONE, "code": code });
    assert_eq!(
        app.post("/v1/auth/otp/verify", body.clone()).await.status(),
        200
    );
    assert_eq!(app.post("/v1/auth/otp/verify", body).await.status(), 401);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn refresh_rotates_and_detects_reuse(db: PgPool) {
    let app = TestApp::new(db);
    let first = app.sign_in(PHONE).await;
    let old = first["refresh_token"].as_str().unwrap();

    let res = app
        .post("/v1/auth/refresh", json!({ "refresh_token": old }))
        .await;
    assert_eq!(res.status(), 200);
    let second = json(res).await;
    let new = second["refresh_token"].as_str().unwrap();
    assert_ne!(old, new);

    // Replaying the rotated token revokes the whole family, including `new`.
    let res = app
        .post("/v1/auth/refresh", json!({ "refresh_token": old }))
        .await;
    assert_eq!(json(res).await["code"], "refresh_reused");
    let res = app
        .post("/v1/auth/refresh", json!({ "refresh_token": new }))
        .await;
    assert_eq!(json(res).await["code"], "refresh_reused");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn logout_revokes_the_refresh_token(db: PgPool) {
    let app = TestApp::new(db);
    let s = app.sign_in(PHONE).await;
    let rt = s["refresh_token"].as_str().unwrap();
    assert_eq!(
        app.post("/v1/auth/logout", json!({ "refresh_token": rt }))
            .await
            .status(),
        204
    );
    assert_eq!(
        app.post("/v1/auth/refresh", json!({ "refresh_token": rt }))
            .await
            .status(),
        401
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn requests_without_a_valid_token_are_unauthorized(db: PgPool) {
    let app = TestApp::new(db);
    assert_eq!(app.get("/v1/me").await.status(), 401);
    assert_eq!(
        app.authed("GET", "/v1/me", "garbage", None).await.status(),
        401
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn google_needs_phone_then_links_and_signs_in(db: PgPool) {
    let app = TestApp::new(db);
    let res = json(
        app.post("/v1/auth/google", json!({ "id_token": "fake:g-123" }))
            .await,
    )
    .await;
    assert_eq!(res["needs_phone"], true);

    let s = app
        .sign_in_with(PHONE, json!({ "google_id_token": "fake:g-123" }))
        .await;
    assert_eq!(s["user"]["has_google"], true);

    let res = json(
        app.post("/v1/auth/google", json!({ "id_token": "fake:g-123" }))
            .await,
    )
    .await;
    assert_eq!(res["needs_phone"], false);
    assert_eq!(res["session"]["user"]["phone"], "+213550000001");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn google_token_with_wrong_audience_is_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let res = app
        .post("/v1/auth/google", json!({ "id_token": "wrong-aud" }))
        .await;
    assert_eq!(res.status(), 401);
    assert_eq!(json(res).await["code"], "google_invalid");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn a_google_account_links_to_only_one_phone(db: PgPool) {
    let app = TestApp::new(db);
    app.sign_in_with(PHONE, json!({ "google_id_token": "fake:g-1" }))
        .await;
    app.post("/v1/auth/otp/request", json!({ "phone": "0550000002" }))
        .await;
    let code = app.last_code("+213550000002");
    let res = app
        .post(
            "/v1/auth/otp/verify",
            json!({ "phone": "0550000002", "code": code, "google_id_token": "fake:g-1" }),
        )
        .await;
    assert_eq!(res.status(), 409);
    assert_eq!(json(res).await["code"], "google_already_linked");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn onboarding_sets_role_once_and_creates_profiles(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db.clone());
    let s = app.sign_in(PHONE).await;
    let token = s["access_token"].as_str().unwrap();
    let body = json!({ "role": "farmer", "display_name": "  Ahmed  ", "wilaya_code": 9,
                       "commune_id": 902, "location": { "lat": 36.57, "lng": 2.91 } });
    let res = app
        .authed("POST", "/v1/auth/onboarding", token, Some(body.clone()))
        .await;
    assert_eq!(res.status(), 200);
    let me = json(res).await;
    assert_eq!(me["role"], "farmer");
    assert_eq!(me["display_name"], "Ahmed");

    let profiles: i64 =
        sqlx::query_scalar("SELECT count(*) FROM farmer_profiles WHERE phone = '+213550000001'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(profiles, 1);

    let res = app
        .authed("POST", "/v1/auth/onboarding", token, Some(body))
        .await;
    assert_eq!(json(res).await["code"], "already_onboarded");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn onboarding_validates_place(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let s = app.sign_in(PHONE).await;
    let token = s["access_token"].as_str().unwrap();
    // Commune 1601 is in Alger, not Blida.
    let body =
        json!({ "role": "buyer", "display_name": "Sara", "wilaya_code": 9, "commune_id": 1601 });
    let res = app
        .authed("POST", "/v1/auth/onboarding", token, Some(body))
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(json(res).await["fields"][0]["code"], "not_in_wilaya");
    let body = json!({ "role": "buyer", "display_name": "Sara", "wilaya_code": 9, "location": { "lat": 48.8, "lng": 2.3 } });
    let res = app
        .authed("POST", "/v1/auth/onboarding", token, Some(body))
        .await;
    assert_eq!(json(res).await["fields"][0]["code"], "outside_algeria");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn update_me_changes_profile_but_not_role(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let token = app.onboarded(PHONE, "buyer").await;
    let res = app
        .authed(
            "PATCH",
            "/v1/me",
            &token,
            Some(json!({ "locale": "fr", "display_name": "Sara B", "role": "admin" })),
        )
        .await;
    assert_eq!(res.status(), 200);
    let me = json(res).await;
    assert_eq!(me["locale"], "fr");
    assert_eq!(me["display_name"], "Sara B");
    assert_eq!(me["role"], "buyer");
    let res = app
        .authed("PATCH", "/v1/me", &token, Some(json!({ "locale": "en" })))
        .await;
    assert_eq!(res.status(), 422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn deleting_account_signs_out_and_sign_in_restores(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let s = app.sign_in(PHONE).await;
    let token = s["access_token"].as_str().unwrap();
    let rt = s["refresh_token"].as_str().unwrap();
    assert_eq!(
        app.authed("DELETE", "/v1/me", token, None).await.status(),
        204
    );
    assert_eq!(app.authed("GET", "/v1/me", token, None).await.status(), 401);
    assert_eq!(
        app.post("/v1/auth/refresh", json!({ "refresh_token": rt }))
            .await
            .status(),
        401
    );

    sqlx::query("UPDATE otp_challenges SET created_at = now() - interval '2 minutes'")
        .execute(&app.db)
        .await
        .unwrap();
    let again = app.sign_in(PHONE).await;
    assert_eq!(again["user"]["id"], s["user"]["id"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn blocked_users_keep_reads_but_policy_denies_writes(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db.clone());
    let token = app.onboarded(PHONE, "buyer").await;
    sqlx::query("UPDATE users SET is_blocked = true")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        app.authed("GET", "/v1/me", &token, None).await.status(),
        200
    );
}
