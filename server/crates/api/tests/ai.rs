mod common;

use common::{TestApp, json, seed_geo};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;

/// `(event, data)` pairs from an SSE body.
async fn sse(res: axum::http::Response<axum::body::Body>) -> Vec<(String, Value)> {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .split("\n\n")
        .filter(|e| !e.trim().is_empty())
        .map(|e| {
            let event = e
                .lines()
                .find_map(|l| l.strip_prefix("event: "))
                .unwrap_or("message")
                .to_owned();
            let data = e
                .lines()
                .find_map(|l| l.strip_prefix("data: "))
                .unwrap_or("null");
            (event, serde_json::from_str(data).unwrap())
        })
        .collect()
}

async fn setup(db: &PgPool) -> (TestApp, String) {
    seed_geo(db).await;
    let app = TestApp::new(db.clone());
    let farmer = app.onboarded("0660000001", "farmer").await;
    (app, farmer)
}

fn ask(text: &str) -> Value {
    json!({ "messages": [{ "role": "user", "text": text }] })
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn streams_answer_and_records_usage(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let res = app
        .authed(
            "POST",
            "/v1/ai/chat",
            &farmer,
            Some(ask("متى أسقي الطماطم؟")),
        )
        .await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.headers()["content-type"], "text/event-stream");
    let events = sse(res).await;
    let text: String = events
        .iter()
        .filter(|(e, _)| e == "delta")
        .map(|(_, d)| d["text"].as_str().unwrap())
        .collect();
    assert_eq!(text, "echo: متى أسقي الطماطم؟");
    let (last, done) = events.last().unwrap();
    assert_eq!(last, "done");
    assert_eq!(done["output_tokens"], 5);
    assert_eq!(done["remaining_today"], 29);

    let (provider, tin, tout): (String, i32, i32) =
        sqlx::query_as("SELECT provider, tokens_in, tokens_out FROM ai_usage")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!((provider.as_str(), tin, tout), ("fake", 10, 5));
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn system_prompt_carries_context_and_verified_knowledge(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    sqlx::query(
        "INSERT INTO crop_types (key, name_ar, name_fr) VALUES ('tomato', 'طماطم', 'Tomate')",
    )
    .execute(&db)
    .await
    .unwrap();
    for (content, verified) in [
        (
            "Arroser les tomates tôt le matin en été pour limiter l'évaporation.",
            true,
        ),
        (
            "Les tomates aiment le sel (faux conseil non vérifié).",
            false,
        ),
    ] {
        sqlx::query("INSERT INTO knowledge_posts (id, topic, content, verified) VALUES (gen_random_uuid(), 'irrigation', $1, $2)")
            .bind(content)
            .bind(verified)
            .execute(&db)
            .await
            .unwrap();
    }
    let listing = json(
        app.authed(
            "POST",
            "/v1/listings",
            &farmer,
            Some(
                json!({ "intent": "offer", "title": "Tomates de plein champ", "wilaya_code": 9,
                         "details": { "kind": "crop", "crop_type_id": 1, "stage": "flowering" } }),
            ),
        )
        .await,
    )
    .await;
    let body = json!({ "messages": [{ "role": "user", "text": "Quand arroser mes tomates ?" }],
                       "context": { "listing_id": listing["id"] }, "locale": "fr" });
    let res = app.authed("POST", "/v1/ai/chat", &farmer, Some(body)).await;
    assert_eq!(res.status(), 200);
    sse(res).await;

    let req = app.ai.requests.lock().unwrap().last().cloned().unwrap();
    assert!(req.system.contains("Reply in French"), "{}", req.system);
    assert!(
        req.system
            .contains("The user is a farmer in the wilaya of Blida")
    );
    assert!(
        req.system.contains("Tomates de plein champ") && req.system.contains("Stage: flowering")
    );
    assert!(req.system.contains("tôt le matin"), "verified tip included");
    assert!(
        !req.system.contains("faux conseil"),
        "unverified tip excluded"
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn daily_quota_is_enforced(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    sqlx::query(
        "INSERT INTO ai_usage (user_id, provider, tokens_in, tokens_out)
         SELECT id, 'fake', 1, 1 FROM users, generate_series(1, 30)",
    )
    .execute(&db)
    .await
    .unwrap();
    let res = app
        .authed("POST", "/v1/ai/chat", &farmer, Some(ask("hello")))
        .await;
    assert_eq!(res.status(), 429);
    assert_eq!(json(res).await["code"], "ai_quota_exceeded");
    // Yesterday's usage does not count.
    sqlx::query("UPDATE ai_usage SET at = now() - interval '1 day'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        app.authed("POST", "/v1/ai/chat", &farmer, Some(ask("hello")))
            .await
            .status(),
        200
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn rejects_bad_conversations_and_anonymous_users(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let ends_with_assistant = json!({ "messages": [{ "role": "user", "text": "a" }, { "role": "assistant", "text": "b" }] });
    let res = app
        .authed("POST", "/v1/ai/chat", &farmer, Some(ends_with_assistant))
        .await;
    assert_eq!(json(res).await["fields"][0]["code"], "must_end_with_user");
    let too_long = ask(&"x".repeat(2001));
    assert_eq!(
        app.authed("POST", "/v1/ai/chat", &farmer, Some(too_long))
            .await
            .status(),
        422
    );
    let other_media = json!({ "messages": [{ "role": "user", "text": "what is this?" }],
                              "media_id": "0190f3f0-0000-7000-8000-000000000001" });
    let res = app
        .authed("POST", "/v1/ai/chat", &farmer, Some(other_media))
        .await;
    assert_eq!(json(res).await["fields"][0]["code"], "unknown_media");
    assert_eq!(app.post("/v1/ai/chat", ask("hi")).await.status(), 401);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn disabled_when_no_provider(db: PgPool) {
    let (mut app, farmer) = setup(&db).await;
    let mut state = app.state.clone();
    state.ai = None;
    app.router = api::app(state);
    let res = app
        .authed("POST", "/v1/ai/chat", &farmer, Some(ask("hi")))
        .await;
    assert_eq!(res.status(), 503);
    assert_eq!(json(res).await["code"], "ai_disabled");
}
