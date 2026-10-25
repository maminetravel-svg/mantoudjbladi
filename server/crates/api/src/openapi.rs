use std::time::Duration;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use http::StatusCode;
use tower_http::timeout::TimeoutLayer;
use utoipa_axum::router::OpenApiRouter;

use crate::{AppState, error::Problem, routes};

#[derive(OpenApi)]
#[openapi(
    info(title = "Mantoudj Bladi API", version = "1", license(name = "Proprietary", identifier = "LicenseRef-Proprietary")),
    servers((url = "/")),
    components(schemas(Problem)),
    modifiers(&BearerAuth),
)]
struct ApiDoc;

struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}

/// All documented `/v1` routes. `rate_limited` adds the tight per-IP limit on sign-in.
pub fn router(rate_limited: bool) -> OpenApiRouter<AppState> {
    let mut auth = routes::auth::router();
    if rate_limited {
        auth = auth.layer(routes::rate_limit::auth());
    }
    let v1 = OpenApiRouter::new()
        .merge(routes::geo::router())
        .merge(auth)
        .merge(routes::me::router())
        .merge(routes::catalog::router())
        .merge(routes::farmers::router())
        .merge(routes::mandates::router())
        .merge(routes::listings::router())
        .merge(routes::requests::router())
        .merge(routes::admin::router())
        .merge(routes::inbox::router())
        .merge(routes::videos::router())
        .merge(routes::ai::router())
        .merge(routes::app::router())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(15),
        ))
        // Uploads set their own, longer timeout.
        .merge(routes::media::router())
        .merge(routes::app::upload_router());
    OpenApiRouter::with_openapi(ApiDoc::openapi()).nest("/v1", v1)
}

/// The OpenAPI document as pretty JSON (used by `just gen-api`).
pub fn spec_json() -> String {
    router(false)
        .into_openapi()
        .to_pretty_json()
        .expect("openapi serializes")
}
