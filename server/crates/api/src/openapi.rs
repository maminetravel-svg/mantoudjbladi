use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::{AppState, error::Problem, routes};

#[derive(OpenApi)]
#[openapi(
    info(title = "Mantoudj Bladi API", version = "1", license(name = "Proprietary", identifier = "LicenseRef-Proprietary")),
    servers((url = "/")),
    components(schemas(Problem))
)]
struct ApiDoc;

/// All documented `/v1` routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(ApiDoc::openapi()).nest("/v1", routes::geo::router())
}

/// The OpenAPI document as pretty JSON (used by `just gen-api`).
pub fn spec_json() -> String {
    router()
        .into_openapi()
        .to_pretty_json()
        .expect("openapi serializes")
}
