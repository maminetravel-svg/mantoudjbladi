//! Reference geography: wilayas and their communes. Public, cacheable for a day.

use axum::{
    Json,
    extract::{Path, State},
    http::header,
    response::IntoResponse,
};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    error::{ApiError, ApiResult},
};

const CACHE_DAY: (header::HeaderName, &str) = (
    header::CACHE_CONTROL,
    "public, max-age=86400, stale-while-revalidate=604800",
);

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_wilayas))
        .routes(routes!(list_communes))
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct Wilaya {
    pub code: i16,
    pub name_ar: String,
    pub name_fr: String,
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct Commune {
    pub id: i32,
    pub name_ar: String,
    pub name_fr: String,
}

/// List all wilayas.
#[utoipa::path(get, path = "/geo/wilayas", tag = "geo",
    security(()),
    responses((status = 200, description = "All wilayas", body = Vec<Wilaya>)))]
async fn list_wilayas(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let rows: Vec<Wilaya> =
        sqlx::query_as("SELECT code, name_ar, name_fr FROM wilayas ORDER BY code")
            .fetch_all(&state.db)
            .await?;
    Ok(([CACHE_DAY], Json(rows)))
}

/// List the communes of a wilaya.
#[utoipa::path(get, path = "/geo/wilayas/{code}/communes", tag = "geo",
    security(()),
    params(("code" = i16, Path, description = "Wilaya code, 1..=58")),
    responses(
        (status = 200, description = "Communes of the wilaya", body = Vec<Commune>),
        (status = 404, description = "Unknown wilaya", body = crate::error::Problem),
        (status = 422, description = "Invalid wilaya code", body = crate::error::Problem),
    ))]
async fn list_communes(
    State(state): State<AppState>,
    Path(code): Path<i16>,
) -> ApiResult<impl IntoResponse> {
    if !(1..=58).contains(&code) {
        return Err(ApiError::field("code", "out_of_range"));
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM wilayas WHERE code = $1)")
        .bind(code)
        .fetch_one(&state.db)
        .await?;
    if !exists {
        return Err(ApiError::NotFound);
    }
    let rows: Vec<Commune> = sqlx::query_as(
        "SELECT id, name_ar, name_fr FROM communes WHERE wilaya_code = $1 ORDER BY name_fr",
    )
    .bind(code)
    .fetch_all(&state.db)
    .await?;
    Ok(([CACHE_DAY], Json(rows)))
}
