//! Crop and equipment type catalogs. Public, cacheable for a day.

use axum::{Json, extract::State, http::header, response::IntoResponse};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{AppState, error::ApiResult};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(crop_types))
        .routes(routes!(equipment_types))
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct CatalogItem {
    pub id: i32,
    pub key: String,
    pub name_ar: String,
    pub name_fr: String,
    pub emoji: Option<String>,
}

const CACHE_DAY: (header::HeaderName, &str) = (header::CACHE_CONTROL, "public, max-age=86400");

/// Active crop types, in display order.
#[utoipa::path(get, path = "/catalog/crop-types", tag = "catalog", security(()),
    responses((status = 200, description = "Crop types", body = Vec<CatalogItem>)))]
async fn crop_types(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let rows: Vec<CatalogItem> = sqlx::query_as(
        "SELECT id, key, name_ar, name_fr, emoji FROM crop_types WHERE active ORDER BY sort, id",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(([CACHE_DAY], Json(rows)))
}

/// Active equipment types, in display order.
#[utoipa::path(get, path = "/catalog/equipment-types", tag = "catalog", security(()),
    responses((status = 200, description = "Equipment types", body = Vec<CatalogItem>)))]
async fn equipment_types(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let rows: Vec<CatalogItem> = sqlx::query_as(
        "SELECT id, key, name_ar, name_fr, emoji FROM equipment_types WHERE active ORDER BY sort, id",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(([CACHE_DAY], Json(rows)))
}
