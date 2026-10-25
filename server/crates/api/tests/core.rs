mod common;

use axum::{body::Body, http::Request};
use common::{TestApp, json, seed_geo};
use sqlx::PgPool;

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn health_and_readiness(db: PgPool) {
    let app = TestApp::new(db);
    assert_eq!(app.get("/healthz").await.status(), 200);
    assert_eq!(app.get("/readyz").await.status(), 200);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn responses_carry_a_request_id(db: PgPool) {
    let app = TestApp::new(db);
    let res = app.get("/healthz").await;
    assert!(res.headers().contains_key("x-request-id"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn lists_wilayas_with_cache_headers(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let res = app.get("/v1/geo/wilayas").await;
    assert_eq!(res.status(), 200);
    assert!(
        res.headers()["cache-control"]
            .to_str()
            .unwrap()
            .contains("max-age=86400")
    );
    let body = json(res).await;
    assert_eq!(body[0]["code"], 9);
    assert_eq!(body[1]["name_fr"], "Alger");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn lists_communes_of_a_wilaya(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let body = json(app.get("/v1/geo/wilayas/9/communes").await).await;
    let names: Vec<_> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name_fr"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Blida", "Boufarik"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn invalid_input_returns_problem_json(db: PgPool) {
    let app = TestApp::new(db);
    let res = app.get("/v1/geo/wilayas/99/communes").await;
    assert_eq!(res.status(), 422);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
    let body = json(res).await;
    assert_eq!(body["code"], "validation_failed");
    assert_eq!(body["fields"][0]["field"], "code");
    assert_eq!(body["fields"][0]["code"], "out_of_range");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn unknown_wilaya_is_not_found(db: PgPool) {
    seed_geo(&db).await;
    let app = TestApp::new(db);
    let res = app.get("/v1/geo/wilayas/30/communes").await;
    assert_eq!(res.status(), 404);
    assert_eq!(json(res).await["code"], "not_found");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn cors_allows_the_tauri_android_origin(db: PgPool) {
    let app = TestApp::new(db);
    let res = app
        .send(
            Request::builder()
                .method("OPTIONS")
                .uri("/v1/geo/wilayas")
                .header("origin", "https://tauri.localhost")
                .header("access-control-request-method", "GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(
        res.headers()["access-control-allow-origin"],
        "https://tauri.localhost"
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn openapi_documents_the_v1_routes(db: PgPool) {
    let app = TestApp::new(db);
    let spec = json(app.get("/openapi.json").await).await;
    assert!(spec["paths"]["/v1/geo/wilayas"]["get"].is_object());
    assert!(spec["paths"]["/v1/geo/wilayas/{code}/communes"]["get"].is_object());
    assert!(spec["components"]["schemas"]["Problem"].is_object());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn malformed_json_body_returns_problem_json(db: PgPool) {
    let app = TestApp::new(db);
    let res = app
        .post("/v1/auth/otp/request", serde_json::json!({ "phone": 5 }))
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
    let body = json(res).await;
    assert_eq!(body["code"], "invalid_body");
    assert!(body["detail"].as_str().unwrap().contains("phone"));
}
