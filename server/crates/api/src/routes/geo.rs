//! Reference geography: wilayas and their communes. Public, cacheable for a day.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::header,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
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
        .routes(routes!(locate))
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

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct LocateQuery {
    pub lat: f64,
    pub lng: f64,
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct Located {
    pub wilaya_code: i16,
    pub wilaya_name_ar: String,
    pub wilaya_name_fr: String,
    pub commune_id: i32,
    pub commune_name_ar: String,
    pub commune_name_fr: String,
    /// Distance from the point to the commune centroid.
    pub distance_m: f64,
}

/// The commune whose centroid is nearest to a point (reverse lookup for pins).
#[utoipa::path(get, path = "/geo/locate", tag = "geo",
    security(()),
    params(LocateQuery),
    responses(
        (status = 200, description = "Nearest commune", body = Located),
        (status = 404, description = "No commune within 100 km", body = crate::error::Problem),
        (status = 422, description = "Coordinates out of range", body = crate::error::Problem),
    ))]
async fn locate(
    State(state): State<AppState>,
    Query(q): Query<LocateQuery>,
) -> ApiResult<impl IntoResponse> {
    if !(-90.0..=90.0).contains(&q.lat) {
        return Err(ApiError::field("lat", "out_of_range"));
    }
    if !(-180.0..=180.0).contains(&q.lng) {
        return Err(ApiError::field("lng", "out_of_range"));
    }
    let row: Option<Located> = sqlx::query_as(
        "WITH p AS (SELECT ST_SetSRID(ST_MakePoint($2, $1), 4326)::geography g)
         SELECT w.code AS wilaya_code, w.name_ar AS wilaya_name_ar, w.name_fr AS wilaya_name_fr,
                c.id AS commune_id, c.name_ar AS commune_name_ar, c.name_fr AS commune_name_fr,
                ST_Distance(c.centroid, p.g) AS distance_m
         FROM communes c JOIN wilayas w ON w.code = c.wilaya_code, p
         WHERE c.centroid IS NOT NULL AND ST_DWithin(c.centroid, p.g, 100000)
         ORDER BY c.centroid <-> p.g LIMIT 1",
    )
    .bind(q.lat)
    .bind(q.lng)
    .fetch_optional(&state.db)
    .await?;
    Ok(([CACHE_DAY], Json(row.ok_or(ApiError::NotFound)?)))
}
