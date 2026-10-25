//! Farmer profiles (with or without a login) and the Agents who manage them.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use domain::{Role, phone::normalize_dz_mobile, policy::Action};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser, Page, Pagination},
    facts,
    routes::me::{LatLng, validate_display_name, validate_place},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_farmer))
        .routes(routes!(get_farmer, update_farmer))
        .routes(routes!(my_farmers))
        .routes(routes!(nearby_agents))
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct FarmerProfile {
    pub id: Uuid,
    pub display_name: String,
    /// Only shown to the Farmer and the Agents who manage them.
    pub phone: Option<String>,
    pub wilaya_code: i16,
    pub commune_id: Option<i32>,
    pub bio: Option<String>,
    pub trust_score: i16,
    pub deals_completed: i32,
    /// Whether the Farmer has their own login.
    pub has_login: bool,
    /// Agent holding the active Mandate.
    pub agent_id: Option<Uuid>,
    pub agent_name: Option<String>,
}

const FARMER_SELECT: &str = "
    SELECT f.id, f.display_name, f.phone, f.wilaya_code, f.commune_id, f.bio, f.trust_score,
           f.deals_completed, f.user_id IS NOT NULL AS has_login, m.agent_id, a.display_name AS agent_name
    FROM farmer_profiles f
    LEFT JOIN mandates m ON m.farmer_id = f.id AND m.status = 'active'
    LEFT JOIN users a ON a.id = m.agent_id";

async fn load(state: &AppState, id: Uuid, show_phone: bool) -> ApiResult<FarmerProfile> {
    let mut f: FarmerProfile = sqlx::query_as(&format!("{FARMER_SELECT} WHERE f.id = $1"))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;
    if !show_phone {
        f.phone = None;
    }
    Ok(f)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewFarmer {
    pub display_name: String,
    pub phone: Option<String>,
    pub wilaya_code: i16,
    pub commune_id: Option<i32>,
    pub location: Option<LatLng>,
    pub bio: Option<String>,
    /// Client-generated UUID; retrying with the same value returns the same Farmer.
    pub client_ref: Option<Uuid>,
}

/// An Agent registers a Farmer who has no login. The Agent gets an active
/// Mandate for them. If the Farmer later signs up with the same phone, the
/// profile becomes theirs.
#[utoipa::path(post, path = "/farmers", tag = "farmers", security(("bearer" = [])), request_body = NewFarmer,
    responses(
        (status = 201, description = "Created", body = FarmerProfile),
        (status = 200, description = "Already created with this client_ref", body = FarmerProfile),
        (status = 403, description = "Only Agents can register Farmers", body = crate::error::Problem),
        (status = 422, description = "Invalid input", body = crate::error::Problem),
    ))]
async fn create_farmer(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<NewFarmer>,
) -> ApiResult<(StatusCode, Json<FarmerProfile>)> {
    facts::require(&user, &Action::CreateFarmerProfile)?;
    if let Some(r) = body.client_ref {
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM farmer_profiles WHERE client_ref = $1 AND created_by_agent_id = $2",
        )
        .bind(r)
        .bind(user.id)
        .fetch_optional(&state.db)
        .await?;
        if let Some(id) = existing {
            return Ok((StatusCode::OK, Json(load(&state, id, true).await?)));
        }
    }
    let name = validate_display_name(&body.display_name)?;
    let phone = body
        .phone
        .as_deref()
        .map(|p| normalize_dz_mobile(p).ok_or_else(|| ApiError::field("phone", "invalid_phone")))
        .transpose()?;
    let loc = body.location.map(|l| l.validate("location")).transpose()?;
    let bio = validate_bio(body.bio)?;

    let mut tx = state.db.begin().await?;
    validate_place(&mut *tx, body.wilaya_code, body.commune_id).await?;
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO farmer_profiles
            (id, created_by_agent_id, display_name, phone, wilaya_code, commune_id, location, bio, client_ref)
         VALUES ($1, $2, $3, $4, $5, $6, ST_SetSRID(ST_MakePoint($8, $7), 4326)::geography, $9, $10)",
    )
    .bind(id)
    .bind(user.id)
    .bind(&name)
    .bind(&phone)
    .bind(body.wilaya_code)
    .bind(body.commune_id)
    .bind(loc.map(|l| l.lat))
    .bind(loc.map(|l| l.lng))
    .bind(&bio)
    .bind(body.client_ref)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO mandates (id, farmer_id, agent_id, status, decided_at) VALUES ($1, $2, $3, 'active', now())",
    )
    .bind(Uuid::now_v7())
    .bind(id)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(load(&state, id, true).await?)))
}

fn validate_bio(bio: Option<String>) -> ApiResult<Option<String>> {
    match bio.map(|b| b.trim().to_owned()).filter(|b| !b.is_empty()) {
        Some(b) if b.chars().count() > 1000 => Err(ApiError::field("bio", "too_long")),
        b => Ok(b),
    }
}

/// A Farmer profile. The phone is visible only to those who manage it.
#[utoipa::path(get, path = "/farmers/{id}", tag = "farmers", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "Farmer", body = FarmerProfile),
              (status = 404, description = "Not found", body = crate::error::Problem)))]
async fn get_farmer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<FarmerProfile>> {
    let f = facts::farmer(&state.db, id).await?;
    let manages = domain::policy::can(&user.actor, &Action::EditFarmerProfile(&f));
    Ok(Json(load(&state, id, manages).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateFarmer {
    pub display_name: Option<String>,
    pub phone: Option<String>,
    pub wilaya_code: Option<i16>,
    pub commune_id: Option<i32>,
    pub location: Option<LatLng>,
    pub bio: Option<String>,
}

/// Edit a Farmer profile (the Farmer, or their Agent).
#[utoipa::path(patch, path = "/farmers/{id}", tag = "farmers", security(("bearer" = [])),
    params(("id" = Uuid, Path)), request_body = UpdateFarmer,
    responses((status = 200, description = "Updated", body = FarmerProfile),
              (status = 403, description = "Not allowed", body = crate::error::Problem)))]
async fn update_farmer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateFarmer>,
) -> ApiResult<Json<FarmerProfile>> {
    let f = facts::farmer(&state.db, id).await?;
    facts::require(&user, &Action::EditFarmerProfile(&f))?;
    let name = body
        .display_name
        .as_deref()
        .map(validate_display_name)
        .transpose()?;
    // A Farmer with a login keeps the phone they verified.
    if body.phone.is_some() && f.user_id.is_some() {
        return Err(ApiError::field("phone", "verified_phone_locked"));
    }
    let phone = body
        .phone
        .as_deref()
        .map(|p| normalize_dz_mobile(p).ok_or_else(|| ApiError::field("phone", "invalid_phone")))
        .transpose()?;
    let loc = body.location.map(|l| l.validate("location")).transpose()?;
    let bio = validate_bio(body.bio)?;
    if body.commune_id.is_some() && body.wilaya_code.is_none() {
        return Err(ApiError::field("wilaya_code", "required"));
    }
    if let Some(w) = body.wilaya_code {
        validate_place(&state.db, w, body.commune_id).await?;
    }
    sqlx::query(
        "UPDATE farmer_profiles SET
            display_name = COALESCE($2, display_name),
            phone = COALESCE($3, phone),
            wilaya_code = COALESCE($4, wilaya_code),
            commune_id = CASE WHEN $4::smallint IS NULL THEN commune_id ELSE $5 END,
            location = COALESCE(ST_SetSRID(ST_MakePoint($7, $6), 4326)::geography, location),
            bio = COALESCE($8, bio)
         WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(phone)
    .bind(body.wilaya_code)
    .bind(body.commune_id)
    .bind(loc.map(|l| l.lat))
    .bind(loc.map(|l| l.lng))
    .bind(bio)
    .execute(&state.db)
    .await?;
    Ok(Json(load(&state, id, true).await?))
}

/// Farmers the signed-in Agent manages, newest first.
#[utoipa::path(get, path = "/agents/me/farmers", tag = "farmers", security(("bearer" = [])),
    params(Pagination),
    responses((status = 200, description = "Farmers", body = Page<FarmerProfile>)))]
async fn my_farmers(
    State(state): State<AppState>,
    user: AuthUser,
    page: Pagination,
) -> ApiResult<Json<Page<FarmerProfile>>> {
    if user.role() != Some(Role::Agent) {
        return Err(ApiError::Forbidden);
    }
    let limit = page.limit();
    let rows: Vec<FarmerProfile> = sqlx::query_as(&format!(
        "{FARMER_SELECT}
         WHERE (m.agent_id = $1
                OR (f.created_by_agent_id = $1 AND f.user_id IS NULL AND m.agent_id IS NULL))
           AND ($2::uuid IS NULL OR f.id < $2)
         ORDER BY f.id DESC LIMIT $3"
    ))
    .bind(user.id)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(Page::from_rows(rows, limit, |f| f.id)))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NearbyQuery {
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    /// Search radius, 1..=300 km (default 50).
    pub radius_km: Option<f64>,
    /// Used when no position is given.
    pub wilaya_code: Option<i16>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AgentCard {
    pub id: Uuid,
    pub display_name: Option<String>,
    pub wilaya_code: Option<i16>,
    pub verified: bool,
    pub bio: Option<String>,
    /// Absent when searching by wilaya.
    pub distance_km: Option<f64>,
    pub farmers_count: i64,
    pub rating_avg: Option<f64>,
    pub rating_count: i64,
}

/// Agents near a position (by distance), or in a wilaya. Farmers use this
/// to choose who to send a Mandate request to.
#[utoipa::path(get, path = "/agents/nearby", tag = "farmers", security(("bearer" = [])),
    params(NearbyQuery),
    responses((status = 200, description = "Agents, nearest first", body = Vec<AgentCard>),
              (status = 422, description = "Need lat+lng or wilaya_code", body = crate::error::Problem)))]
async fn nearby_agents(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(q): Query<NearbyQuery>,
) -> ApiResult<Json<Vec<AgentCard>>> {
    let point = match (q.lat, q.lng) {
        (Some(lat), Some(lng)) => Some(LatLng { lat, lng }.validate("lat")?),
        (None, None) => None,
        _ => return Err(ApiError::field("lng", "required")),
    };
    if point.is_none() && q.wilaya_code.is_none() {
        return Err(ApiError::field("wilaya_code", "required"));
    }
    let radius = q.radius_km.unwrap_or(50.0);
    if !(1.0..=300.0).contains(&radius) {
        return Err(ApiError::field("radius_km", "out_of_range"));
    }
    let rows: Vec<AgentCard> = sqlx::query_as(
        "WITH here AS (SELECT ST_SetSRID(ST_MakePoint($2, $1), 4326)::geography AS p)
         SELECT u.id, u.display_name, u.wilaya_code, ap.verified, ap.bio,
                CASE WHEN $1::float8 IS NULL THEN NULL ELSE ST_Distance(u.location, here.p) / 1000 END AS distance_km,
                (SELECT count(*) FROM mandates m WHERE m.agent_id = u.id AND m.status = 'active') AS farmers_count,
                (SELECT avg(rating)::float8 FROM reviews r WHERE r.subject_user_id = u.id) AS rating_avg,
                (SELECT count(*) FROM reviews r WHERE r.subject_user_id = u.id) AS rating_count
         FROM users u JOIN agent_profiles ap ON ap.user_id = u.id, here
         WHERE u.role = 'agent' AND NOT u.is_blocked AND u.deleted_at IS NULL
           AND CASE WHEN $1::float8 IS NULL THEN u.wilaya_code = $4
                    ELSE ST_DWithin(u.location, here.p, $3 * 1000) END
         ORDER BY distance_km NULLS LAST, ap.verified DESC, farmers_count DESC
         LIMIT 50",
    )
    .bind(point.map(|p| p.lat))
    .bind(point.map(|p| p.lng))
    .bind(radius)
    .bind(q.wilaya_code)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}
