mod common;

use common::{TestApp, json, seed_geo};
use serde_json::{Value, json};
use sqlx::PgPool;

struct World {
    app: TestApp,
    farmer: String,
    buyer: String,
    buyer2: String,
    crop: String,
    land: String,
}

async fn world(db: &PgPool) -> World {
    seed_geo(db).await;
    sqlx::query("INSERT INTO crop_types (id, key, name_ar, name_fr) VALUES (1, 'tomato', 'طماطم', 'Tomate')")
        .execute(db)
        .await
        .unwrap();
    let app = TestApp::new(db.clone());
    let farmer = app.onboarded("0660000001", "farmer").await;
    let buyer = app.onboarded("0770000001", "buyer").await;
    let buyer2 = app.onboarded("0770000002", "buyer").await;
    let post = |token: String, body: Value| {
        let app = &app;
        async move {
            let res = app.authed("POST", "/v1/listings", &token, Some(body)).await;
            assert_eq!(res.status(), 201);
            json(res).await["id"].as_str().unwrap().to_owned()
        }
    };
    let crop = post(
        farmer.clone(),
        json!({ "intent": "offer", "title": "Tomates", "wilaya_code": 9,
                "details": { "kind": "crop", "crop_type_id": 1, "estimated_quantity_kg": 5000 } }),
    )
    .await;
    let land = post(
        farmer.clone(),
        json!({ "intent": "offer", "title": "Terrain 2 ha", "wilaya_code": 9,
                "details": { "kind": "land", "deal_type": "partnership" } }),
    )
    .await;
    sqlx::query("UPDATE listings SET status = 'approved'")
        .execute(db)
        .await
        .unwrap();
    World {
        app,
        farmer,
        buyer,
        buyer2,
        crop,
        land,
    }
}

async fn pre_order(w: &World, token: &str) -> Value {
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/pre-orders", w.crop),
            token,
            Some(json!({ "quantity_kg": 1000, "price_per_kg_centimes": 7500, "note": "Livraison à Alger" })),
        )
        .await;
    assert_eq!(res.status(), 201);
    json(res).await
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn pre_order_full_lifecycle_reveals_contact_only_after_accept(db: PgPool) {
    let w = world(&db).await;
    let po = pre_order(&w, &w.buyer).await;
    assert_eq!(po["status"], "pending");
    assert_eq!(po["type"], "pre_order");
    assert_eq!(po["contact"], Value::Null);
    let id = po["id"].as_str().unwrap();

    let incoming = json(
        w.app
            .authed("GET", "/v1/requests/incoming", &w.farmer, None)
            .await,
    )
    .await;
    assert_eq!(incoming["items"][0]["id"], id);
    assert_eq!(incoming["items"][0]["contact"], Value::Null);

    // The buyer cannot accept their own request.
    let uri = |action: &str| format!("/v1/requests/pre_order/{id}/{action}");
    assert_eq!(
        w.app
            .authed("POST", &uri("accept"), &w.buyer, None)
            .await
            .status(),
        409
    );
    // A stranger cannot see it at all.
    assert_eq!(
        w.app
            .authed("POST", &uri("accept"), &w.buyer2, None)
            .await
            .status(),
        404
    );

    let accepted = json(w.app.authed("POST", &uri("accept"), &w.farmer, None).await).await;
    assert_eq!(accepted["status"], "accepted");
    assert_eq!(accepted["contact"]["phone_e164"], "+213770000001");
    assert_eq!(
        accepted["contact"]["whatsapp_url"],
        "https://wa.me/213770000001"
    );

    let mine = json(
        w.app
            .authed("GET", "/v1/requests/outgoing", &w.buyer, None)
            .await,
    )
    .await;
    assert_eq!(mine["items"][0]["contact"]["phone_e164"], "+213660000001");
    assert_eq!(mine["items"][0]["contact"]["call_url"], "tel:+213660000001");

    let done = json(
        w.app
            .authed("POST", &uri("complete"), &w.farmer, None)
            .await,
    )
    .await;
    assert_eq!(done["status"], "completed");
    let deals: i32 = sqlx::query_scalar("SELECT deals_completed FROM farmer_profiles")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(deals, 1);

    let kinds: Vec<String> =
        sqlx::query_scalar("SELECT type FROM notifications ORDER BY created_at")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        kinds,
        ["request_received", "request_accepted", "request_completed"]
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn one_pending_request_per_listing_and_buyer(db: PgPool) {
    let w = world(&db).await;
    pre_order(&w, &w.buyer).await;
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/pre-orders", w.crop),
            &w.buyer,
            Some(json!({ "quantity_kg": 10, "price_per_kg_centimes": 1 })),
        )
        .await;
    assert_eq!(res.status(), 409);
    assert_eq!(json(res).await["code"], "request_already_pending");
    // Another buyer is fine.
    pre_order(&w, &w.buyer2).await;
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn request_type_must_fit_listing(db: PgPool) {
    let w = world(&db).await;
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/pre-orders", w.land),
            &w.buyer,
            Some(json!({ "quantity_kg": 10, "price_per_kg_centimes": 1 })),
        )
        .await;
    assert_eq!(json(res).await["fields"][0]["code"], "crop_offers_only");
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/inquiries", w.crop),
            &w.buyer,
            Some(json!({})),
        )
        .await;
    assert_eq!(
        json(res).await["fields"][0]["code"],
        "use_pre_order_or_inspection"
    );
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/inquiries", w.land),
            &w.buyer,
            Some(json!({ "note": "Intéressé par un partenariat" })),
        )
        .await;
    assert_eq!(res.status(), 201);
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/inspection-requests", w.crop),
            &w.buyer,
            Some(json!({ "proposed_date": "2000-01-01" })),
        )
        .await;
    assert_eq!(json(res).await["fields"][0]["code"], "in_the_past");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn owner_cannot_request_own_listing_and_pending_listings_are_closed(db: PgPool) {
    let w = world(&db).await;
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/inquiries", w.land),
            &w.farmer,
            Some(json!({})),
        )
        .await;
    assert_eq!(res.status(), 403);
    sqlx::query("UPDATE listings SET status = 'pending'")
        .execute(&w.app.db)
        .await
        .unwrap();
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/inquiries", w.land),
            &w.buyer,
            Some(json!({})),
        )
        .await;
    assert_eq!(res.status(), 404);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn sender_cancels_and_rejected_is_final(db: PgPool) {
    let w = world(&db).await;
    let a = pre_order(&w, &w.buyer).await;
    let b = pre_order(&w, &w.buyer2).await;
    let a_uri = |x: &str| format!("/v1/requests/pre_order/{}/{x}", a["id"].as_str().unwrap());
    let b_uri = |x: &str| format!("/v1/requests/pre_order/{}/{x}", b["id"].as_str().unwrap());
    assert_eq!(
        json(w.app.authed("POST", &a_uri("cancel"), &w.buyer, None).await).await["status"],
        "cancelled"
    );
    assert_eq!(
        w.app
            .authed("POST", &a_uri("cancel"), &w.farmer, None)
            .await
            .status(),
        409
    );
    assert_eq!(
        json(
            w.app
                .authed("POST", &b_uri("reject"), &w.farmer, None)
                .await
        )
        .await["status"],
        "rejected"
    );
    assert_eq!(
        w.app
            .authed("POST", &b_uri("accept"), &w.farmer, None)
            .await
            .status(),
        409
    );
    // The rejected buyer may ask again.
    pre_order(&w, &w.buyer2).await;
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn pending_cap_per_sender(db: PgPool) {
    let w = world(&db).await;
    // 20 pending inquiries, each on its own Listing.
    for _ in 0..20 {
        sqlx::query(
            "WITH l AS (
                INSERT INTO listings (id, kind, intent, owner_user_id, title, wilaya_code, status)
                SELECT gen_random_uuid(), 'land', 'offer', id, 'Terrain test', 9, 'approved' FROM users WHERE phone = '+213660000001'
                RETURNING id)
             INSERT INTO listing_inquiries (id, listing_id, from_user_id)
             SELECT gen_random_uuid(), l.id, u.id FROM l, users u WHERE u.phone = '+213770000001'",
        )
        .execute(&db)
        .await
        .unwrap();
    }
    let res = w
        .app
        .authed(
            "POST",
            &format!("/v1/listings/{}/inquiries", w.land),
            &w.buyer,
            Some(json!({})),
        )
        .await;
    assert_eq!(res.status(), 429);
    assert_eq!(json(res).await["code"], "too_many_pending_requests");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn reviews_after_completion_update_trust(db: PgPool) {
    let w = world(&db).await;
    let po = pre_order(&w, &w.buyer).await;
    let id = po["id"].as_str().unwrap();
    let review = json!({ "request_type": "pre_order", "request_id": id, "rating": 4, "comment": "Bons produits" });
    let res = w
        .app
        .authed("POST", "/v1/reviews", &w.buyer, Some(review.clone()))
        .await;
    assert_eq!(json(res).await["code"], "request_not_completed");

    w.app
        .authed(
            "POST",
            &format!("/v1/requests/pre_order/{id}/accept"),
            &w.farmer,
            None,
        )
        .await;
    w.app
        .authed(
            "POST",
            &format!("/v1/requests/pre_order/{id}/complete"),
            &w.farmer,
            None,
        )
        .await;

    let res = w
        .app
        .authed("POST", "/v1/reviews", &w.buyer, Some(review.clone()))
        .await;
    assert_eq!(res.status(), 201);
    assert_eq!(json(res).await["rating"], 4);
    let res = w
        .app
        .authed("POST", "/v1/reviews", &w.buyer, Some(review))
        .await;
    assert_eq!(json(res).await["code"], "already_reviewed");

    // The farmer reviews the buyer back.
    let back = json!({ "request_type": "pre_order", "request_id": id, "rating": 5 });
    assert_eq!(
        w.app
            .authed("POST", "/v1/reviews", &w.farmer, Some(back))
            .await
            .status(),
        201
    );
    // A stranger cannot review.
    let other = json!({ "request_type": "pre_order", "request_id": id, "rating": 1 });
    assert_eq!(
        w.app
            .authed("POST", "/v1/reviews", &w.buyer2, Some(other))
            .await
            .status(),
        404
    );

    let (farmer_id, trust): (uuid::Uuid, i16) =
        sqlx::query_as("SELECT id, trust_score FROM farmer_profiles")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(trust, 80);
    let list = json(
        w.app
            .get(&format!("/v1/reviews?farmer_id={farmer_id}"))
            .await,
    )
    .await;
    assert_eq!(list["items"][0]["comment"], "Bons produits");
    let outgoing = json(
        w.app
            .authed(
                "GET",
                "/v1/requests/outgoing?status=completed",
                &w.buyer,
                None,
            )
            .await,
    )
    .await;
    assert_eq!(outgoing["items"][0]["reviewed"], true);
}
