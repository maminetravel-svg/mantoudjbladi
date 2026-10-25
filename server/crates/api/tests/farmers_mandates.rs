mod common;

use common::{TestApp, json, seed_geo};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn setup(db: &PgPool) -> TestApp {
    seed_geo(db).await;
    sqlx::query("INSERT INTO crop_types (key, name_ar, name_fr, sort) VALUES ('tomato', 'طماطم', 'Tomate', 0)")
        .execute(db)
        .await
        .unwrap();
    TestApp::new(db.clone())
}

async fn set_location(db: &PgPool, token_user_phone: &str, lat: f64, lng: f64) {
    sqlx::query("UPDATE users SET location = ST_SetSRID(ST_MakePoint($2, $1), 4326)::geography WHERE phone = $3")
        .bind(lat)
        .bind(lng)
        .bind(token_user_phone)
        .execute(db)
        .await
        .unwrap();
}

async fn user_id(app: &TestApp, token: &str) -> String {
    json(app.authed("GET", "/v1/me", token, None).await).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn catalog_lists_active_types(db: PgPool) {
    let app = setup(&db).await;
    let body = json(app.get("/v1/catalog/crop-types").await).await;
    assert_eq!(body[0]["key"], "tomato");
    assert_eq!(body[0]["name_fr"], "Tomate");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn agent_registers_farmer_and_gets_mandate(db: PgPool) {
    let app = setup(&db).await;
    let agent = app.onboarded("0550000001", "agent").await;
    let body = json!({ "display_name": "Ali", "phone": "0660000001", "wilaya_code": 9, "client_ref": "0190f3f0-0000-7000-8000-000000000001" });
    let res = app
        .authed("POST", "/v1/farmers", &agent, Some(body.clone()))
        .await;
    assert_eq!(res.status(), 201);
    let farmer = json(res).await;
    assert_eq!(farmer["phone"], "+213660000001");
    assert_eq!(farmer["has_login"], false);
    assert_eq!(farmer["agent_id"], user_id(&app, &agent).await);

    // Retrying with the same client_ref is idempotent.
    let res = app.authed("POST", "/v1/farmers", &agent, Some(body)).await;
    assert_eq!(res.status(), 200);
    assert_eq!(json(res).await["id"], farmer["id"]);

    let list = json(
        app.authed("GET", "/v1/agents/me/farmers", &agent, None)
            .await,
    )
    .await;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_agents_register_farmers(db: PgPool) {
    let app = setup(&db).await;
    let buyer = app.onboarded("0550000001", "buyer").await;
    let res = app
        .authed(
            "POST",
            "/v1/farmers",
            &buyer,
            Some(json!({ "display_name": "Ali", "wilaya_code": 9 })),
        )
        .await;
    assert_eq!(res.status(), 403);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn farmer_phone_is_hidden_from_outsiders(db: PgPool) {
    let app = setup(&db).await;
    let agent = app.onboarded("0550000001", "agent").await;
    let buyer = app.onboarded("0550000002", "buyer").await;
    let f = json(
        app.authed(
            "POST",
            "/v1/farmers",
            &agent,
            Some(json!({ "display_name": "Ali", "phone": "0660000001", "wilaya_code": 9 })),
        )
        .await,
    )
    .await;
    let uri = format!("/v1/farmers/{}", f["id"].as_str().unwrap());
    let seen = json(app.authed("GET", &uri, &buyer, None).await).await;
    assert_eq!(seen["phone"], Value::Null);
    let res = app
        .authed("PATCH", &uri, &buyer, Some(json!({ "bio": "hacked" })))
        .await;
    assert_eq!(res.status(), 403);
    let res = app
        .authed(
            "PATCH",
            &uri,
            &agent,
            Some(json!({ "bio": "Tomatoes since 1990" })),
        )
        .await;
    assert_eq!(json(res).await["bio"], "Tomatoes since 1990");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn farmer_signing_up_claims_profile_agent_created(db: PgPool) {
    let app = setup(&db).await;
    let agent = app.onboarded("0550000001", "agent").await;
    let f = json(
        app.authed(
            "POST",
            "/v1/farmers",
            &agent,
            Some(json!({ "display_name": "Ali", "phone": "0660000001", "wilaya_code": 9 })),
        )
        .await,
    )
    .await;
    app.onboarded("0660000001", "farmer").await;
    let profiles: Vec<(uuid::Uuid, bool)> =
        sqlx::query_as("SELECT id, user_id IS NOT NULL FROM farmer_profiles")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(profiles.len(), 1, "no duplicate profile");
    assert_eq!(profiles[0].0.to_string(), f["id"].as_str().unwrap());
    assert!(profiles[0].1, "linked to the new login");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn nearby_agents_sorted_by_distance(db: PgPool) {
    let app = setup(&db).await;
    let farmer = app.onboarded("0660000001", "farmer").await;
    app.onboarded("0550000001", "agent").await;
    app.onboarded("0550000002", "agent").await;
    app.onboarded("0550000003", "agent").await;
    set_location(&db, "+213550000001", 36.47, 2.83).await; // Blida
    set_location(&db, "+213550000002", 36.75, 3.06).await; // Alger, ~40 km
    set_location(&db, "+213550000003", 35.70, -0.63).await; // Oran, far
    let res = app
        .authed(
            "GET",
            "/v1/agents/nearby?lat=36.48&lng=2.83&radius_km=60",
            &farmer,
            None,
        )
        .await;
    let agents = json(res).await;
    let agents = agents.as_array().unwrap();
    assert_eq!(agents.len(), 2);
    assert!(agents[0]["distance_km"].as_f64().unwrap() < 2.0);
    assert!(agents[1]["distance_km"].as_f64().unwrap() > 20.0);

    // Without a position, filter by wilaya (all three onboarded in wilaya 9).
    let by_wilaya = json(
        app.authed("GET", "/v1/agents/nearby?wilaya_code=9", &farmer, None)
            .await,
    )
    .await;
    assert_eq!(by_wilaya.as_array().unwrap().len(), 3);
    let res = app.authed("GET", "/v1/agents/nearby", &farmer, None).await;
    assert_eq!(res.status(), 422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn mandate_lifecycle(db: PgPool) {
    let app = setup(&db).await;
    let farmer = app.onboarded("0660000001", "farmer").await;
    let agent = app.onboarded("0550000001", "agent").await;
    let agent2 = app.onboarded("0550000002", "agent").await;
    let agent_id = user_id(&app, &agent).await;
    let agent2_id = user_id(&app, &agent2).await;

    let res = app
        .authed(
            "POST",
            "/v1/mandates",
            &farmer,
            Some(json!({ "agent_id": agent_id, "commission_pct": 5.5 })),
        )
        .await;
    assert_eq!(res.status(), 201);
    let m = json(res).await;
    assert_eq!(m["status"], "requested");
    assert_eq!(m["commission_pct"], 5.5);
    let id = m["id"].as_str().unwrap();

    // Duplicate request to the same Agent.
    let res = app
        .authed(
            "POST",
            "/v1/mandates",
            &farmer,
            Some(json!({ "agent_id": agent_id })),
        )
        .await;
    assert_eq!(json(res).await["code"], "mandate_already_requested");
    // The Farmer cannot accept their own request; another Agent cannot either.
    assert_eq!(
        app.authed("POST", &format!("/v1/mandates/{id}/accept"), &farmer, None)
            .await
            .status(),
        403
    );
    assert_eq!(
        app.authed("POST", &format!("/v1/mandates/{id}/accept"), &agent2, None)
            .await
            .status(),
        403
    );

    let res = app
        .authed("POST", &format!("/v1/mandates/{id}/accept"), &agent, None)
        .await;
    assert_eq!(json(res).await["status"], "active");
    let res = app
        .authed("POST", &format!("/v1/mandates/{id}/accept"), &agent, None)
        .await;
    assert_eq!(json(res).await["code"], "mandate_invalid_transition");

    // One active Agent at a time.
    let res = app
        .authed(
            "POST",
            "/v1/mandates",
            &farmer,
            Some(json!({ "agent_id": agent2_id })),
        )
        .await;
    assert_eq!(json(res).await["code"], "mandate_already_active");

    let res = app
        .authed("POST", &format!("/v1/mandates/{id}/end"), &farmer, None)
        .await;
    assert_eq!(json(res).await["status"], "ended");

    let mine = json(app.authed("GET", "/v1/mandates/me", &agent, None).await).await;
    assert_eq!(mine.as_array().unwrap().len(), 1);

    // Each step notified the other side.
    let kinds: Vec<String> =
        sqlx::query_scalar("SELECT type FROM notifications ORDER BY created_at")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        kinds,
        ["mandate_requested", "mandate_accepted", "mandate_ended"]
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn agent_loses_access_when_mandate_ends(db: PgPool) {
    let app = setup(&db).await;
    let farmer = app.onboarded("0660000001", "farmer").await;
    let agent = app.onboarded("0550000001", "agent").await;
    let agent_id = user_id(&app, &agent).await;
    let m = json(
        app.authed(
            "POST",
            "/v1/mandates",
            &farmer,
            Some(json!({ "agent_id": agent_id })),
        )
        .await,
    )
    .await;
    let id = m["id"].as_str().unwrap();
    app.authed("POST", &format!("/v1/mandates/{id}/accept"), &agent, None)
        .await;
    let uri = format!("/v1/farmers/{}", m["farmer_id"].as_str().unwrap());
    assert_eq!(
        app.authed("PATCH", &uri, &agent, Some(json!({ "bio": "x y" })))
            .await
            .status(),
        200
    );
    app.authed("POST", &format!("/v1/mandates/{id}/end"), &agent, None)
        .await;
    assert_eq!(
        app.authed("PATCH", &uri, &agent, Some(json!({ "bio": "x y" })))
            .await
            .status(),
        403
    );
}
