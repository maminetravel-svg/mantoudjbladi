#![allow(dead_code)]

use std::sync::Arc;

use api::{AppState, Config};
use axum::{
    Router,
    body::Body,
    http::{Request, Response},
};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestApp {
    pub router: Router,
    pub db: PgPool,
}

impl TestApp {
    pub fn new(db: PgPool) -> Self {
        let state = AppState {
            db: db.clone(),
            config: Arc::new(Config::for_tests(String::new())),
        };
        Self {
            router: api::app(state),
            db,
        }
    }

    pub async fn send(&self, req: Request<Body>) -> Response<Body> {
        self.router.clone().oneshot(req).await.unwrap()
    }

    pub async fn get(&self, uri: &str) -> Response<Body> {
        self.send(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }
}

pub async fn json(res: Response<Body>) -> serde_json::Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

pub async fn seed_geo(db: &PgPool) {
    sqlx::query("INSERT INTO wilayas (code, name_ar, name_fr) VALUES (9, 'البليدة', 'Blida'), (16, 'الجزائر', 'Alger')")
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
