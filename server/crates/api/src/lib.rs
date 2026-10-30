//! HTTP API: router, middleware, OpenAPI.

pub mod auth;
pub mod config;
pub mod error;
pub mod extract;
pub mod facts;
pub mod flags;
pub mod notify;
pub mod openapi;
pub mod push;
pub mod routes;
pub mod state;

use std::time::Duration;

use axum::{Router, http::HeaderName};
use tower_http::{
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};

pub use config::{AppEnv, Config};
pub use state::AppState;

const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// Builds the full application router with all middleware.
pub fn app(state: AppState) -> Router {
    // Rate limits are a production concern (plan 00 §10); dev and tests run unthrottled.
    let rate_limited = matches!(state.config.env, AppEnv::Staging | AppEnv::Prod);
    let (router, api) = openapi::router(rate_limited).split_for_parts();
    let api_json = api.clone();

    let mut router = router
        .route(
            "/openapi.json",
            axum::routing::get(move || async move { axum::Json(api_json) }),
        )
        .merge(routes::health::router());

    if state.config.env == AppEnv::Dev {
        use utoipa_scalar::Servable;
        router = router.merge(utoipa_scalar::Scalar::with_url("/docs", api));
        // In production Caddy serves media; in dev the API does.
        let files = tower::ServiceBuilder::new()
            .layer(tower_http::set_header::SetResponseHeaderLayer::overriding(
                http::header::CACHE_CONTROL,
                http::HeaderValue::from_static("public, max-age=31536000, immutable"),
            ))
            .service(tower_http::services::ServeDir::new(
                &state.config.media.root,
            ));
        router = router.nest_service("/media", files);
    }

    let cors = cors_layer(&state.config);

    let router = router
        .with_state(state)
        // Upload routes raise this with their own DefaultBodyLimit.
        .layer(axum::extract::DefaultBodyLimit::max(1024 * 1024))
        .layer(CompressionLayer::new());

    let router = if rate_limited {
        router.layer(routes::rate_limit::global())
    } else {
        router
    };

    router
        .layer(cors)
        .layer(PropagateRequestIdLayer::new(REQUEST_ID))
        .layer(TraceLayer::new_for_http().make_span_with(|req: &http::Request<_>| {
            let id = req
                .headers()
                .get(&REQUEST_ID)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("-");
            tracing::info_span!("http", method = %req.method(), uri = %req.uri(), request_id = %id)
        }))
        .layer(SetRequestIdLayer::new(REQUEST_ID, MakeRequestUuid))
}

fn cors_layer(config: &Config) -> CorsLayer {
    let origins: Vec<http::HeaderValue> = config
        .cors_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            http::Method::GET,
            http::Method::POST,
            http::Method::PATCH,
            http::Method::DELETE,
        ])
        .allow_headers([
            http::header::AUTHORIZATION,
            http::header::CONTENT_TYPE,
            http::header::ACCEPT_LANGUAGE,
            http::header::IF_MATCH,
        ])
        // Offline edits send the ETag back as If-Match.
        .expose_headers([http::header::ETAG])
        .max_age(Duration::from_secs(3600))
}
