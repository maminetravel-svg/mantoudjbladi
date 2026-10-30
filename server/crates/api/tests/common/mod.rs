#![allow(dead_code)]

use std::sync::Arc;

use adapters::{ai::FakeAi, google::FakeGoogle, push::FakePush, sms::FakeSms};
use api::{AppState, Config, auth::Tokens};
use axum::{
    Router,
    body::Body,
    http::{Request, Response},
};
use http_body_util::BodyExt;
use media::LocalDiskStore;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestApp {
    pub router: Router,
    pub db: PgPool,
    pub sms: FakeSms,
    pub state: AppState,
    /// Image variants land here; removed when the test ends.
    pub media_dir: Arc<tempfile::TempDir>,
    /// Records every AI request.
    pub ai: FakeAi,
    pub push: FakePush,
}

impl TestApp {
    pub fn new(db: PgPool) -> Self {
        // Show server-side errors in failing tests (`cargo test -- --nocapture`).
        let _ = tracing_subscriber::fmt()
            .with_test_writer()
            .with_env_filter("api=error")
            .try_init();
        let config = Config::for_tests(String::new());
        let sms = FakeSms::default();
        let media_dir = Arc::new(tempfile::tempdir().unwrap());
        let ai = FakeAi::default();
        let push = FakePush::default();
        let state = AppState {
            db: db.clone(),
            tokens: Tokens::new(&config.jwt_secret),
            media: Arc::new(LocalDiskStore::new(
                media_dir.path(),
                &config.media.base_url,
            )),
            config: Arc::new(config),
            sms: Arc::new(sms.clone()),
            google: Arc::new(FakeGoogle),
            image_slots: Arc::new(tokio::sync::Semaphore::new(2)),
            videos: Default::default(),
            ai: Some(Arc::new(ai.clone())),
            push: Arc::new(push.clone()),
            flags: Default::default(),
        };
        Self {
            router: api::app(state.clone()),
            db,
            sms,
            state,
            media_dir,
            ai,
            push,
        }
    }

    pub async fn send(&self, req: Request<Body>) -> Response<Body> {
        self.router.clone().oneshot(req).await.unwrap()
    }

    pub async fn get(&self, uri: &str) -> Response<Body> {
        self.send(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }

    pub async fn post(&self, uri: &str, body: Value) -> Response<Body> {
        self.send(
            Request::post(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
    }

    pub async fn authed(
        &self,
        method: &str,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> Response<Body> {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", format!("Bearer {token}"))
            .header("content-type", "application/json");
        let body = body
            .map(|b| Body::from(b.to_string()))
            .unwrap_or_else(Body::empty);
        self.send(req.body(body).unwrap()).await
    }

    /// The 6-digit code last texted to `e164`.
    pub fn last_code(&self, e164: &str) -> String {
        let text = self.sms.last_to(e164).expect("an SMS was sent");
        text.chars().filter(char::is_ascii_digit).collect()
    }

    /// Requests and verifies an OTP for a national number like `0550000001`.
    pub async fn sign_in(&self, phone: &str) -> Value {
        self.sign_in_with(phone, json!({})).await
    }

    /// Like `sign_in`, merging `extra` fields into the verify body.
    pub async fn sign_in_with(&self, phone: &str, extra: Value) -> Value {
        let res = self
            .post("/v1/auth/otp/request", json!({ "phone": phone }))
            .await;
        assert_eq!(res.status(), 202);
        let code = self.last_code(&e164(phone));
        let mut body = json!({ "phone": phone, "code": code });
        body.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let res = self.post("/v1/auth/otp/verify", body).await;
        assert_eq!(res.status(), 200);
        json(res).await
    }

    /// Signs in and completes onboarding; returns the access token.
    pub async fn onboarded(&self, phone: &str, role: &str) -> String {
        let session = self.sign_in(phone).await;
        let token = session["access_token"].as_str().unwrap().to_owned();
        let res = self
            .authed(
                "POST",
                "/v1/auth/onboarding",
                &token,
                Some(json!({ "role": role, "display_name": "Test User", "wilaya_code": 9 })),
            )
            .await;
        assert_eq!(res.status(), 200);
        token
    }
}

pub fn e164(national: &str) -> String {
    format!("+213{}", national.trim_start_matches('0'))
}

pub async fn json(res: Response<Body>) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

pub async fn seed_geo(db: &PgPool) {
    sqlx::query(
        "INSERT INTO wilayas (code, name_ar, name_fr) VALUES (9, 'البليدة', 'Blida'), (16, 'الجزائر', 'Alger')",
    )
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO communes (id, wilaya_code, name_ar, name_fr) VALUES
         (901, 9, 'البليدة', 'Blida'), (902, 9, 'بوفاريك', 'Boufarik'), (1601, 16, 'الجزائر الوسطى', 'Alger Centre')",
    )
    .execute(db)
    .await
    .unwrap();
}
