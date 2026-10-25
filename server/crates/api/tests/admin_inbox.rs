mod common;

use common::{TestApp, json, seed_geo};
use serde_json::{Value, json};
use sqlx::PgPool;

struct World {
    app: TestApp,
    admin: String,
    farmer: String,
    buyer: String,
    listing: String,
}

async fn world(db: &PgPool) -> World {
    seed_geo(db).await;
    sqlx::query(
        "INSERT INTO crop_types (key, name_ar, name_fr) VALUES ('tomato', 'طماطم', 'Tomate')",
    )
    .execute(db)
    .await
    .unwrap();
    let app = TestApp::new(db.clone());
    let admin = app.sign_in("0550000099").await["access_token"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("UPDATE users SET is_admin = true, admin_level = 1 WHERE phone = '+213550000099'")
        .execute(db)
        .await
        .unwrap();
    let farmer = app.onboarded("0660000001", "farmer").await;
    let buyer = app.onboarded("0770000001", "buyer").await;
    let res = app
        .authed(
            "POST",
            "/v1/listings",
            &farmer,
            Some(
                json!({ "intent": "offer", "title": "Tomates", "wilaya_code": 9,
                         "details": { "kind": "crop", "crop_type_id": 1 } }),
            ),
        )
        .await;
    let listing = json(res).await["id"].as_str().unwrap().to_owned();
    World {
        app,
        admin,
        farmer,
        buyer,
        listing,
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn non_admins_are_forbidden(db: PgPool) {
    let w = world(&db).await;
    for (m, uri) in [
        ("GET", "/v1/admin/queue".to_owned()),
        ("GET", "/v1/admin/stats".to_owned()),
        ("GET", "/v1/admin/users".to_owned()),
        ("POST", format!("/v1/admin/listings/{}/approve", w.listing)),
    ] {
        assert_eq!(
            w.app.authed(m, &uri, &w.farmer, None).await.status(),
            403,
            "{uri}"
        );
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn approve_publishes_and_notifies(db: PgPool) {
    let w = world(&db).await;
    let q = json(w.app.authed("GET", "/v1/admin/queue", &w.admin, None).await).await;
    assert_eq!(q["items"][0]["id"], w.listing);

    let uri = format!("/v1/admin/listings/{}/approve", w.listing);
    assert_eq!(
        w.app.authed("POST", &uri, &w.admin, None).await.status(),
        204
    );
    assert_eq!(
        json(w.app.authed("POST", &uri, &w.admin, None).await).await["code"],
        "not_pending"
    );
    let found = json(w.app.get("/v1/listings").await).await;
    assert_eq!(found["items"][0]["id"], w.listing);

    let inbox = json(
        w.app
            .authed("GET", "/v1/notifications", &w.farmer, None)
            .await,
    )
    .await;
    assert_eq!(inbox["items"][0]["type"], "listing_approved");
    assert_eq!(inbox["items"][0]["payload"]["listing_id"], w.listing);
    let audit: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE action = 'listing.approve'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(audit, 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn reject_shows_reason_to_owner(db: PgPool) {
    let w = world(&db).await;
    let uri = format!("/v1/admin/listings/{}/reject", w.listing);
    let res = w
        .app
        .authed("POST", &uri, &w.admin, Some(json!({ "reason": "x" })))
        .await;
    assert_eq!(res.status(), 422);
    let reason = "Les photos ne montrent pas la récolte";
    assert_eq!(
        w.app
            .authed("POST", &uri, &w.admin, Some(json!({ "reason": reason })))
            .await
            .status(),
        204
    );
    let l = json(
        w.app
            .authed(
                "GET",
                &format!("/v1/listings/{}", w.listing),
                &w.farmer,
                None,
            )
            .await,
    )
    .await;
    assert_eq!(l["status"], "rejected");
    assert_eq!(l["rejection_reason"], reason);
    let inbox = json(
        w.app
            .authed("GET", "/v1/notifications", &w.farmer, None)
            .await,
    )
    .await;
    assert_eq!(inbox["items"][0]["payload"]["reason"], reason);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn block_signs_out_and_denies_writes(db: PgPool) {
    let w = world(&db).await;
    let users = json(
        w.app
            .authed("GET", "/v1/admin/users?q=0770", &w.admin, None)
            .await,
    )
    .await;
    assert_eq!(users["items"].as_array().unwrap().len(), 1);
    let buyer_id = users["items"][0]["id"].as_str().unwrap().to_owned();
    let uri = format!("/v1/admin/users/{buyer_id}/block");
    assert_eq!(
        w.app.authed("POST", &uri, &w.admin, None).await.status(),
        204
    );

    let res = w
        .app
        .authed(
            "POST",
            "/v1/listings",
            &w.buyer,
            Some(
                json!({ "intent": "wanted", "title": "Cherche tracteur", "wilaya_code": 9,
                         "details": { "kind": "crop", "crop_type_id": 1 } }),
            ),
        )
        .await;
    assert_eq!(res.status(), 403);
    let blocked = json(
        w.app
            .authed("GET", "/v1/admin/users?blocked=true", &w.admin, None)
            .await,
    )
    .await;
    assert_eq!(blocked["items"][0]["id"], buyer_id);

    // Admins cannot block other admins without super-admin rights, nor themselves.
    let me = json(w.app.authed("GET", "/v1/me", &w.admin, None).await).await;
    let self_uri = format!("/v1/admin/users/{}/block", me["id"].as_str().unwrap());
    assert_eq!(
        json(w.app.authed("POST", &self_uri, &w.admin, None).await).await["code"],
        "cannot_block_self"
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn verify_agent_and_catalog_upsert(db: PgPool) {
    let w = world(&db).await;
    let agent = w.app.onboarded("0550000001", "agent").await;
    let agent_id = json(w.app.authed("GET", "/v1/me", &agent, None).await).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let uri = format!("/v1/admin/agents/{agent_id}/verify");
    assert_eq!(
        w.app.authed("POST", &uri, &w.admin, None).await.status(),
        204
    );
    let cards = json(
        w.app
            .authed("GET", "/v1/agents/nearby?wilaya_code=9", &w.farmer, None)
            .await,
    )
    .await;
    assert_eq!(cards[0]["verified"], true);

    let entry =
        json!({ "key": "olive", "name_ar": "زيتون", "name_fr": "Olive", "emoji": "🫒", "sort": 5 });
    assert_eq!(
        w.app
            .authed("PUT", "/v1/admin/catalog/crop-types", &w.admin, Some(entry))
            .await
            .status(),
        204
    );
    let list = json(w.app.get("/v1/catalog/crop-types").await).await;
    assert!(list.as_array().unwrap().iter().any(|c| c["key"] == "olive"));
    let hide = json!({ "key": "olive", "name_ar": "زيتون", "name_fr": "Olive", "active": false });
    w.app
        .authed("PUT", "/v1/admin/catalog/crop-types", &w.admin, Some(hide))
        .await;
    let list = json(w.app.get("/v1/catalog/crop-types").await).await;
    assert!(!list.as_array().unwrap().iter().any(|c| c["key"] == "olive"));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn stats_counts(db: PgPool) {
    let w = world(&db).await;
    let s = json(w.app.authed("GET", "/v1/admin/stats", &w.admin, None).await).await;
    assert_eq!(s["pending_queue"], 1);
    assert_eq!(s["listings"]["crop"]["pending"], 1);
    assert_eq!(s["users_by_role"]["farmer"], 1);
    assert_eq!(s["users_by_role"]["none"], 1);
    assert!(
        s["signups_last_30_days"].as_array().unwrap()[0]["count"]
            .as_i64()
            .unwrap()
            >= 3
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn inbox_read_flow_and_devices(db: PgPool) {
    let w = world(&db).await;
    w.app
        .authed(
            "POST",
            &format!("/v1/admin/listings/{}/approve", w.listing),
            &w.admin,
            None,
        )
        .await;
    let count = |token: String| {
        let app = &w.app;
        async move {
            json(
                app.authed("GET", "/v1/notifications/unread-count", &token, None)
                    .await,
            )
            .await["unread"]
                .clone()
        }
    };
    assert_eq!(count(w.farmer.clone()).await, 1);
    assert_eq!(
        w.app
            .authed("POST", "/v1/notifications/read", &w.farmer, Some(json!({})))
            .await
            .status(),
        204
    );
    assert_eq!(count(w.farmer.clone()).await, 0);
    let inbox = json(
        w.app
            .authed("GET", "/v1/notifications", &w.farmer, None)
            .await,
    )
    .await;
    assert_eq!(inbox["items"][0]["read"], true);

    let dev = json!({ "fcm_token": "tok-123", "platform": "android", "app_version": "1.0.0" });
    let a = json(
        w.app
            .authed("POST", "/v1/devices", &w.farmer, Some(dev.clone()))
            .await,
    )
    .await;
    // Same token, other user: moves, same row.
    let b = json(
        w.app
            .authed("POST", "/v1/devices", &w.buyer, Some(dev))
            .await,
    )
    .await;
    assert_eq!(a["id"], b["id"]);
    let owner: String =
        sqlx::query_scalar("SELECT u.phone FROM devices d JOIN users u ON u.id = d.user_id")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(owner, "+213770000001");
    let uri = format!("/v1/devices/{}", a["id"].as_str().unwrap());
    assert_eq!(
        w.app.authed("DELETE", &uri, &w.buyer, None).await.status(),
        204
    );
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM devices")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn knowledge_needs_verification(db: PgPool) {
    let w = world(&db).await;
    let body =
        json!({ "topic": "irrigation", "content": "Arroser les tomates tôt le matin en été." });
    let res = w
        .app
        .authed("POST", "/v1/knowledge", &w.farmer, Some(body))
        .await;
    assert_eq!(res.status(), 201);
    let id = json(res).await["id"].as_str().unwrap().to_owned();
    let empty = json(w.app.get("/v1/knowledge").await).await;
    assert_eq!(empty["items"], Value::Array(vec![]));
    let uri = format!("/v1/admin/knowledge/{id}/verify");
    assert_eq!(
        w.app.authed("POST", &uri, &w.farmer, None).await.status(),
        403
    );
    assert_eq!(
        w.app.authed("POST", &uri, &w.admin, None).await.status(),
        204
    );
    let found = json(w.app.get("/v1/knowledge?q=tomates%20matin").await).await;
    assert_eq!(found["items"][0]["id"], id);
}
