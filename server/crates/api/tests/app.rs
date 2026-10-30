mod common;

use axum::{body::Body, http::Request};
use common::{TestApp, json, seed_geo};
use sqlx::PgPool;

async fn super_admin(app: &TestApp) -> String {
    let token = app.onboarded("0550000099", "buyer").await;
    sqlx::query("UPDATE users SET is_admin = true, admin_level = 2 WHERE phone = '+213550000099'")
        .execute(&app.db)
        .await
        .unwrap();
    token
}

fn multipart(token: &str, fields: &[(&str, &str)], apk: &[u8]) -> Request<Body> {
    let boundary = "XBOUNDARYX";
    let mut body = Vec::new();
    for (k, v) in fields {
        body.extend(
            format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n")
                .as_bytes(),
        );
    }
    body.extend(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"apk\"; filename=\"a.apk\"\r\n\
             Content-Type: application/vnd.android.package-archive\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend(apk);
    body.extend(format!("\r\n--{boundary}--\r\n").as_bytes());
    Request::post("/v1/admin/releases")
        .header("authorization", format!("Bearer {token}"))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap()
}

const RELEASE: [(&str, &str); 4] = [
    ("version_code", "7"),
    ("version_name", "1.2.0"),
    ("min_supported_code", "5"),
    ("notes_fr", "Corrections"),
];

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn version_check_without_releases(db: PgPool) {
    let app = TestApp::new(db);
    let body = json(app.get("/v1/app/version?platform=android&code=1").await).await;
    assert!(body["latest"].is_null());
    assert_eq!(body["update_available"], false);
    assert_eq!(app.get("/v1/app/apk/latest").await.status(), 404);
    let res = app.get("/v1/app/version?platform=symbian&code=1").await;
    assert_eq!(res.status(), 422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn super_admin_publishes_a_release(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let token = super_admin(&app).await;
    let apk = b"PK\x03\x04fake-apk-bytes";
    let res = app.send(multipart(&token, &RELEASE, apk)).await;
    assert_eq!(res.status(), 201);
    let body = json(res).await;
    assert_eq!(body["version_code"], 7);
    assert_eq!(body["sha256"].as_str().unwrap().len(), 64);
    let url = body["apk_url"].as_str().unwrap();
    assert!(url.ends_with("apk/mantoudj-bladi-1.2.0-7.apk"), "{url}");
    assert!(
        app.media_dir
            .path()
            .join("apk/mantoudj-bladi-1.2.0-7.apk")
            .exists()
    );

    // Same code again → conflict.
    let res = app.send(multipart(&token, &RELEASE, apk)).await;
    assert_eq!(res.status(), 409);

    let old = json(app.get("/v1/app/version?platform=android&code=4").await).await;
    assert_eq!(old["update_available"], true);
    assert_eq!(old["update_required"], true);
    let mid = json(app.get("/v1/app/version?platform=android&code=6").await).await;
    assert_eq!(mid["update_available"], true);
    assert_eq!(mid["update_required"], false);
    let cur = json(app.get("/v1/app/version?platform=android&code=7").await).await;
    assert_eq!(cur["update_available"], false);

    let res = app.get("/v1/app/apk/latest").await;
    assert_eq!(res.status(), 303);
    assert_eq!(res.headers()["location"], url);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn release_upload_is_guarded_and_validated(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let buyer = app.onboarded("0550000001", "buyer").await;
    let res = app.send(multipart(&buyer, &RELEASE, b"PK\x03\x04x")).await;
    assert_eq!(res.status(), 403);

    let token = super_admin(&app).await;
    let res = app.send(multipart(&token, &RELEASE, b"not a zip")).await;
    assert_eq!(res.status(), 422);
    let bad = [
        ("version_code", "3"),
        ("version_name", "1.0.0"),
        ("min_supported_code", "4"),
    ];
    let res = app.send(multipart(&token, &bad, b"PK\x03\x04x")).await;
    assert_eq!(res.status(), 422);
    assert_eq!(json(res).await["fields"][0]["field"], "min_supported_code");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn release_notifies_users_with_devices(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let buyer = app.onboarded("0550000001", "buyer").await;
    let res = app
        .authed(
            "POST",
            "/v1/devices",
            &buyer,
            Some(serde_json::json!({ "platform": "android", "fcm_token": "tok-1" })),
        )
        .await;
    assert!(res.status().is_success(), "{}", res.status());
    let token = super_admin(&app).await;
    assert_eq!(
        app.send(multipart(&token, &RELEASE, b"PK\x03\x04x"))
            .await
            .status(),
        201
    );
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM notifications WHERE type = 'app_update_available'",
    )
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn locate_finds_the_nearest_commune(db: PgPool) {
    seed_geo(&db).await;
    sqlx::query(
        "UPDATE communes SET centroid = ST_SetSRID(ST_MakePoint(lng, lat), 4326)::geography
         FROM (VALUES (901, 2.83, 36.47), (902, 2.91, 36.57), (1601, 3.06, 36.77)) v(id, lng, lat)
         WHERE communes.id = v.id",
    )
    .execute(&db)
    .await
    .unwrap();
    let app = TestApp::new(db);
    let body = json(app.get("/v1/geo/locate?lat=36.56&lng=2.90").await).await;
    assert_eq!(body["commune_id"], 902);
    assert_eq!(body["wilaya_code"], 9);
    assert_eq!(body["wilaya_name_fr"], "Blida");

    // Middle of the Atlantic: nothing within 100 km.
    assert_eq!(app.get("/v1/geo/locate?lat=30&lng=-30").await.status(), 404);
    assert_eq!(app.get("/v1/geo/locate?lat=99&lng=0").await.status(), 422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn public_stats_are_open(db: PgPool) {
    let app = TestApp::new(db);
    let res = app.get("/v1/stats/public").await;
    assert_eq!(res.status(), 200);
    let body = json(res).await;
    assert_eq!(body["approved_listings"], 0);
    assert!(body["listings_by_wilaya"].is_object());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn kill_switches_pause_signups_and_ai(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let existing = app.onboarded("0550000001", "buyer").await;
    sqlx::query("INSERT INTO app_config (key, value) VALUES ('registrations_enabled', 'false'), ('ai_enabled', 'false')")
        .execute(&app.db)
        .await
        .unwrap();
    app.state.flags.reset();

    // New phone: refused at verify.
    app.post(
        "/v1/auth/otp/request",
        serde_json::json!({ "phone": "0550000002" }),
    )
    .await;
    let code = app.last_code("+213550000002");
    let res = app
        .post(
            "/v1/auth/otp/verify",
            serde_json::json!({ "phone": "0550000002", "code": code }),
        )
        .await;
    assert_eq!(res.status(), 403);
    assert_eq!(json(res).await["code"], "registrations_closed");
    // An existing account still signs in.
    sqlx::query("INSERT INTO users (id, phone) VALUES ($1, '+213550000003')")
        .bind(uuid::Uuid::now_v7())
        .execute(&app.db)
        .await
        .unwrap();
    app.sign_in("0550000003").await;

    let res = app
        .authed(
            "POST",
            "/v1/ai/chat",
            &existing,
            Some(serde_json::json!({ "messages": [{ "role": "user", "text": "hi" }] })),
        )
        .await;
    assert_eq!(res.status(), 503);
    assert_eq!(json(res).await["code"], "ai_disabled");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn ci_publishes_with_the_release_token(db: PgPool) {
    let app = TestApp::new(db);
    let res = app
        .send(multipart(
            "test-release-token-test-release-token",
            &RELEASE,
            b"PK\x03\x04x",
        ))
        .await;
    assert_eq!(res.status(), 201);
    let res = app
        .send(multipart("wrong-token", &RELEASE, b"PK\x03\x04x"))
        .await;
    assert_eq!(res.status(), 401);
}
