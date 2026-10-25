mod common;

use common::{TestApp, json, seed_geo};
use serde_json::{Value, json};
use sqlx::PgPool;

struct World {
    app: TestApp,
    farmer: String,
    agent: String,
    buyer: String,
    farmer_profile: String,
}

async fn world(db: &PgPool) -> World {
    seed_geo(db).await;
    for sql in [
        "INSERT INTO crop_types (id, key, name_ar, name_fr) VALUES (1, 'tomato', 'طماطم', 'Tomate'), (2, 'potato', 'بطاطا', 'Pomme de terre')",
        "INSERT INTO equipment_types (id, key, name_ar, name_fr) VALUES (1, 'tractors', 'جرارات', 'Tracteurs')",
    ] {
        sqlx::query(sql).execute(db).await.unwrap();
    }
    let app = TestApp::new(db.clone());
    let farmer = app.onboarded("0660000001", "farmer").await;
    let agent = app.onboarded("0550000001", "agent").await;
    let buyer = app.onboarded("0770000001", "buyer").await;
    let farmer_profile: uuid::Uuid = sqlx::query_scalar("SELECT id FROM farmer_profiles")
        .fetch_one(db)
        .await
        .unwrap();
    World {
        app,
        farmer,
        agent,
        buyer,
        farmer_profile: farmer_profile.to_string(),
    }
}

fn crop_body(title: &str) -> Value {
    json!({
        "intent": "offer", "title": title, "description": "Récolte de saison, qualité extra",
        "wilaya_code": 9, "commune_id": 901, "location": { "lat": 36.47, "lng": 2.83 },
        "price": { "dzd_centimes": 8000, "unit": "per_kg" },
        "youtube_urls": ["https://youtu.be/dQw4w9WgXcQ"],
        "details": { "kind": "crop", "crop_type_id": 1, "stage": "ready", "planting_date": "2026-03-01",
                     "expected_harvest": "2026-07-01", "estimated_quantity_kg": 5000 }
    })
}

async fn approve(db: &PgPool, id: &str) {
    sqlx::query("UPDATE listings SET status = 'approved', approved_at = now() WHERE id = $1::uuid")
        .bind(id)
        .execute(db)
        .await
        .unwrap();
}

async fn create(w: &World, token: &str, body: Value) -> Value {
    let res = w
        .app
        .authed("POST", "/v1/listings", token, Some(body))
        .await;
    let status = res.status();
    let bytes = http_body_util::BodyExt::collect(res.into_body())
        .await
        .unwrap()
        .to_bytes();
    let text = String::from_utf8_lossy(&bytes);
    assert_eq!(status, 201, "{text}");
    serde_json::from_slice(&bytes).unwrap()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn farmer_posts_crop_offer_pending_approval(db: PgPool) {
    let w = world(&db).await;
    let l = create(&w, &w.farmer, crop_body("Tomates de Blida")).await;
    assert_eq!(l["status"], "pending");
    assert_eq!(l["kind"], "crop");
    assert_eq!(l["farmer"]["id"], w.farmer_profile);
    assert_eq!(l["details"]["stage"], "ready");
    assert_eq!(l["details"]["planting_date"], "2026-03-01");
    assert_eq!(l["youtube_video_ids"][0], "dQw4w9WgXcQ");
    assert_eq!(l["price"]["dzd_centimes"], 8000);
    assert_eq!(l["location"]["lat"], 36.47);
    assert_eq!(l["can_manage"], true);

    // Pending listings are hidden from buyers and from search.
    let uri = format!("/v1/listings/{}", l["id"].as_str().unwrap());
    assert_eq!(
        w.app.authed("GET", &uri, &w.buyer, None).await.status(),
        404
    );
    let found = json(w.app.get("/v1/listings").await).await;
    assert_eq!(found["items"].as_array().unwrap().len(), 0);

    approve(&db, l["id"].as_str().unwrap()).await;
    let seen = json(w.app.authed("GET", &uri, &w.buyer, None).await).await;
    assert_eq!(seen["can_manage"], false);
    assert!(seen.get("phone").is_none());
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_mandated_agent_posts_for_a_farmer(db: PgPool) {
    let w = world(&db).await;
    let mut body = crop_body("Tomates");
    body["farmer_id"] = json!(w.farmer_profile);
    assert_eq!(
        w.app
            .authed("POST", "/v1/listings", &w.agent, Some(body.clone()))
            .await
            .status(),
        403
    );

    let agent_id = json(w.app.authed("GET", "/v1/me", &w.agent, None).await).await["id"].clone();
    let m = json(
        w.app
            .authed(
                "POST",
                "/v1/mandates",
                &w.farmer,
                Some(json!({ "agent_id": agent_id })),
            )
            .await,
    )
    .await;
    w.app
        .authed(
            "POST",
            &format!("/v1/mandates/{}/accept", m["id"].as_str().unwrap()),
            &w.agent,
            None,
        )
        .await;
    let l = create(&w, &w.agent, body).await;
    assert_eq!(l["farmer"]["id"], w.farmer_profile);

    // The farmer sees it in their listings too.
    let mine = json(
        w.app
            .authed("GET", "/v1/listings/mine", &w.farmer, None)
            .await,
    )
    .await;
    assert_eq!(mine["items"][0]["id"], l["id"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn buyer_cannot_post_crop_offer_but_can_post_wanted(db: PgPool) {
    let w = world(&db).await;
    let res = w
        .app
        .authed("POST", "/v1/listings", &w.buyer, Some(crop_body("Tomates")))
        .await;
    assert_eq!(res.status(), 422);
    assert_eq!(json(res).await["fields"][0]["field"], "farmer_id");

    let wanted = json!({ "intent": "wanted", "title": "Je cherche 2 tonnes de pommes de terre",
                         "wilaya_code": 16, "details": { "kind": "crop", "crop_type_id": 2, "estimated_quantity_kg": 2000 } });
    let l = create(&w, &w.buyer, wanted).await;
    assert_eq!(l["intent"], "wanted");
    assert_eq!(l["farmer"], Value::Null);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn validation_errors(db: PgPool) {
    let w = world(&db).await;
    let cases = [
        (json!({ "title": "ab" }), "title"),
        (
            json!({ "youtube_urls": ["https://vimeo.com/1"] }),
            "youtube_urls[0]",
        ),
        (json!({ "commune_id": 1601 }), "commune_id"),
        (
            json!({ "location": { "lat": 48.8, "lng": 2.3 } }),
            "location",
        ),
        (
            json!({ "details": { "kind": "crop", "crop_type_id": 99 } }),
            "details.crop_type_id",
        ),
        (
            json!({ "details": { "kind": "crop", "crop_type_id": 1, "planting_date": "2026-05-01", "expected_harvest": "2026-01-01" } }),
            "details.expected_harvest",
        ),
    ];
    for (patch, field) in cases {
        let mut body = crop_body("Tomates");
        body.as_object_mut()
            .unwrap()
            .extend(patch.as_object().unwrap().clone());
        let res = w
            .app
            .authed("POST", "/v1/listings", &w.farmer, Some(body))
            .await;
        assert_eq!(res.status(), 422, "{field}");
        assert_eq!(json(res).await["fields"][0]["field"], field);
    }
    let equipment = json!({ "intent": "offer", "title": "Tracteur", "wilaya_code": 9,
                            "details": { "kind": "equipment", "equipment_type_id": 1, "deal_type": "partnership" } });
    let res = w
        .app
        .authed("POST", "/v1/listings", &w.buyer, Some(equipment))
        .await;
    assert_eq!(json(res).await["fields"][0]["field"], "details.deal_type");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn create_is_idempotent_with_client_ref(db: PgPool) {
    let w = world(&db).await;
    let mut body = crop_body("Tomates");
    body["client_ref"] = json!("0190f3f0-0000-7000-8000-0000000000aa");
    let a = create(&w, &w.farmer, body.clone()).await;
    let res = w
        .app
        .authed("POST", "/v1/listings", &w.farmer, Some(body))
        .await;
    assert_eq!(res.status(), 200);
    assert_eq!(json(res).await["id"], a["id"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn search_filters_text_and_distance(db: PgPool) {
    let w = world(&db).await;
    let tomatoes = create(&w, &w.farmer, crop_body("Tomates de Blida")).await;
    let mut potatoes = crop_body("Pommes de terre fraîches");
    potatoes["details"]["crop_type_id"] = json!(2);
    potatoes["wilaya_code"] = json!(16);
    potatoes["commune_id"] = json!(1601);
    potatoes["location"] = json!({ "lat": 36.75, "lng": 3.06 });
    potatoes["price"] = json!({ "dzd_centimes": 5000, "unit": "per_kg" });
    let potatoes = create(&w, &w.farmer, potatoes).await;
    let land = json!({ "intent": "offer", "title": "Terrain agricole 5 ha", "wilaya_code": 9,
                       "location": { "lat": 36.40, "lng": 2.70 },
                       "details": { "kind": "land", "area_m2": 50000, "deal_type": "rent" } });
    let land = create(&w, &w.buyer, land).await;
    for l in [&tomatoes, &potatoes, &land] {
        approve(&db, l["id"].as_str().unwrap()).await;
    }

    let ids = |v: Value| -> Vec<String> {
        v["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap().to_owned())
            .collect()
    };
    let id = |l: &Value| l["id"].as_str().unwrap().to_owned();

    assert_eq!(ids(json(w.app.get("/v1/listings").await).await).len(), 3);
    assert_eq!(
        ids(json(w.app.get("/v1/listings?kind=land").await).await),
        [id(&land)]
    );
    assert_eq!(
        ids(json(w.app.get("/v1/listings?wilaya_code=16").await).await),
        [id(&potatoes)]
    );
    assert_eq!(
        ids(json(w.app.get("/v1/listings?crop_type_id=1").await).await),
        [id(&tomatoes)]
    );
    assert_eq!(
        ids(json(w.app.get("/v1/listings?deal_type=rent").await).await),
        [id(&land)]
    );
    assert_eq!(
        ids(json(w.app.get("/v1/listings?max_price=6000").await).await),
        [id(&potatoes)]
    );
    // Accent-insensitive full text.
    assert_eq!(
        ids(json(w.app.get("/v1/listings?q=fraiches").await).await),
        [id(&potatoes)]
    );
    // Typo tolerance via trigram.
    assert_eq!(
        ids(json(w.app.get("/v1/listings?q=Tomates%20de%20Blid").await).await),
        [id(&tomatoes)]
    );
    let near = json(
        w.app
            .get("/v1/listings?lat=36.47&lng=2.83&sort=nearest&radius_km=20")
            .await,
    )
    .await;
    assert_eq!(ids(near.clone()), [id(&tomatoes), id(&land)]);
    assert!(near["items"][0]["distance_km"].as_f64().unwrap() < 1.0);
    let cheap_first = ids(json(w.app.get("/v1/listings?kind=crop&sort=price_asc").await).await);
    assert_eq!(cheap_first, [id(&potatoes), id(&tomatoes)]);
    assert_eq!(w.app.get("/v1/listings?sort=nearest").await.status(), 422);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn recent_feed_paginates_with_cursor(db: PgPool) {
    let w = world(&db).await;
    for i in 0..5 {
        let l = create(&w, &w.farmer, crop_body(&format!("Tomates lot {i}"))).await;
        approve(&db, l["id"].as_str().unwrap()).await;
    }
    let p1 = json(w.app.get("/v1/listings?limit=2").await).await;
    assert_eq!(p1["items"].as_array().unwrap().len(), 2);
    let c = p1["next_cursor"].as_str().unwrap();
    let p2 = json(w.app.get(&format!("/v1/listings?limit=2&cursor={c}")).await).await;
    let p3 = json(
        w.app
            .get(&format!(
                "/v1/listings?limit=2&cursor={}",
                p2["next_cursor"].as_str().unwrap()
            ))
            .await,
    )
    .await;
    assert_eq!(p3["items"].as_array().unwrap().len(), 1);
    assert!(p3.get("next_cursor").is_none());
    assert_ne!(p1["items"][0]["id"], p2["items"][0]["id"]);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn editing_content_resubmits_and_if_match_detects_conflicts(db: PgPool) {
    let w = world(&db).await;
    let l = create(&w, &w.farmer, crop_body("Tomates")).await;
    let id = l["id"].as_str().unwrap();
    approve(&db, id).await;
    let uri = format!("/v1/listings/{id}");
    let res = w.app.authed("GET", &uri, &w.farmer, None).await;
    let etag = res.headers()["etag"].to_str().unwrap().to_owned();

    // A price change keeps it approved.
    let req = axum::http::Request::builder()
        .method("PATCH")
        .uri(&uri)
        .header("authorization", format!("Bearer {}", w.farmer))
        .header("content-type", "application/json")
        .header("if-match", &etag)
        .body(axum::body::Body::from(
            json!({ "price": { "dzd_centimes": 7000, "unit": "per_kg" } }).to_string(),
        ))
        .unwrap();
    let res = w.app.send(req).await;
    assert_eq!(res.status(), 200);
    let new_etag = res.headers()["etag"].to_str().unwrap().to_owned();
    let updated = json(res).await;
    assert_eq!(updated["status"], "approved");
    assert_eq!(updated["price"]["dzd_centimes"], 7000);

    // The old ETag is stale now.
    let req = axum::http::Request::builder()
        .method("PATCH")
        .uri(&uri)
        .header("authorization", format!("Bearer {}", w.farmer))
        .header("content-type", "application/json")
        .header("if-match", &etag)
        .body(axum::body::Body::from(
            json!({ "negotiable": false }).to_string(),
        ))
        .unwrap();
    let res = w.app.send(req).await;
    assert_eq!(res.status(), 412);
    assert_eq!(json(res).await["code"], "listing_changed");
    assert_ne!(etag, new_etag);

    // Changing the title sends it back for review; removing the price works.
    let res = w
        .app
        .authed(
            "PATCH",
            &uri,
            &w.farmer,
            Some(json!({ "title": "Tomates bio", "price": null })),
        )
        .await;
    let updated = json(res).await;
    assert_eq!(updated["status"], "pending");
    assert_eq!(updated["price"], Value::Null);

    assert_eq!(
        w.app
            .authed("PATCH", &uri, &w.buyer, Some(json!({ "title": "hacked" })))
            .await
            .status(),
        403
    );
    let res = w
        .app
        .authed(
            "PATCH",
            &uri,
            &w.farmer,
            Some(json!({ "details": { "kind": "land", "deal_type": "rent" } })),
        )
        .await;
    assert_eq!(json(res).await["fields"][0]["code"], "cannot_change");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn archive_hides_listing(db: PgPool) {
    let w = world(&db).await;
    let l = create(&w, &w.farmer, crop_body("Tomates")).await;
    let uri = format!("/v1/listings/{}", l["id"].as_str().unwrap());
    assert_eq!(
        w.app.authed("DELETE", &uri, &w.buyer, None).await.status(),
        403
    );
    assert_eq!(
        w.app.authed("DELETE", &uri, &w.farmer, None).await.status(),
        204
    );
    assert_eq!(
        w.app.authed("GET", &uri, &w.farmer, None).await.status(),
        404
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn map_returns_geojson_in_bbox(db: PgPool) {
    let w = world(&db).await;
    let l = create(&w, &w.farmer, crop_body("Tomates")).await;
    approve(&db, l["id"].as_str().unwrap()).await;
    let fc = json(w.app.get("/v1/listings/map?bbox=2.5,36.0,3.5,37.0").await).await;
    assert_eq!(fc["type"], "FeatureCollection");
    assert_eq!(fc["features"][0]["geometry"]["coordinates"][0], 2.83);
    assert_eq!(fc["features"][0]["properties"]["id"], l["id"]);
    let empty = json(w.app.get("/v1/listings/map?bbox=-1.0,35.0,0.0,36.0").await).await;
    assert_eq!(empty["features"].as_array().unwrap().len(), 0);
    assert_eq!(w.app.get("/v1/listings/map?bbox=1,2,3").await.status(), 422);
}
