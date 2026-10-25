//! The signed-in user's own account.

use axum::{Json, extract::State, http::StatusCode};
use domain::Role;
use serde::{Deserialize, Serialize};
use sqlx::PgExecutor;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(get_me, update_me, delete_me))
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Me {
    pub id: Uuid,
    pub phone: String,
    pub display_name: Option<String>,
    #[sqlx(try_from = "Option<String>")]
    #[schema(value_type = Option<Role>)]
    pub role: OptRole,
    pub wilaya_code: Option<i16>,
    pub commune_id: Option<i32>,
    pub locale: String,
    pub is_admin: bool,
    pub admin_level: i16,
    pub has_google: bool,
    #[sqlx(try_from = "serde_json::Value")]
    pub notification_prefs: NotificationPrefs,
}

/// Push channels; inbox entries are kept either way.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub struct NotificationPrefs {
    #[serde(default = "on")]
    pub requests: bool,
    #[serde(default = "on")]
    pub moderation: bool,
    #[serde(default = "on")]
    pub general: bool,
}

fn on() -> bool {
    true
}

impl From<serde_json::Value> for NotificationPrefs {
    fn from(v: serde_json::Value) -> Self {
        serde_json::from_value(v).unwrap_or(Self {
            requests: true,
            moderation: true,
            general: true,
        })
    }
}

/// `Option<Role>` read from the `user_role` enum as text.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct OptRole(pub Option<Role>);

impl From<Option<String>> for OptRole {
    fn from(v: Option<String>) -> Self {
        OptRole(v.as_deref().and_then(Role::parse))
    }
}

pub async fn load(db: impl PgExecutor<'_>, id: Uuid) -> ApiResult<Me> {
    Ok(sqlx::query_as(
        "SELECT id, phone, display_name, role::text AS role, wilaya_code, commune_id, locale,
                is_admin, admin_level, google_sub IS NOT NULL AS has_google, notification_prefs
         FROM users WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(db)
    .await?)
}

/// The signed-in user.
#[utoipa::path(get, path = "/me", tag = "me", security(("bearer" = [])),
    responses((status = 200, description = "Current user", body = Me),
              (status = 401, description = "Not signed in", body = crate::error::Problem)))]
async fn get_me(State(state): State<AppState>, user: AuthUser) -> ApiResult<Json<Me>> {
    Ok(Json(load(&state.db, user.id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateMe {
    pub display_name: Option<String>,
    /// `ar` or `fr`.
    pub locale: Option<String>,
    pub wilaya_code: Option<i16>,
    pub commune_id: Option<i32>,
    pub location: Option<LatLng>,
    pub notification_prefs: Option<NotificationPrefs>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
pub struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

impl LatLng {
    /// Roughly Algeria's bounding box.
    pub fn validate(self, field: &str) -> ApiResult<Self> {
        if (18.0..=38.0).contains(&self.lat) && (-9.0..=12.5).contains(&self.lng) {
            Ok(self)
        } else {
            Err(ApiError::field(field, "outside_algeria"))
        }
    }
}

pub fn validate_display_name(name: &str) -> ApiResult<String> {
    let name = name.trim();
    let len = name.chars().count();
    if !(2..=60).contains(&len) {
        return Err(ApiError::field("display_name", "length"));
    }
    Ok(name.to_owned())
}

/// Checks that the wilaya exists and the commune (if any) belongs to it.
pub async fn validate_place(
    db: impl PgExecutor<'_>,
    wilaya: i16,
    commune: Option<i32>,
) -> ApiResult<()> {
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM wilayas WHERE code = $1)
            AND ($2::int IS NULL OR EXISTS (SELECT 1 FROM communes WHERE id = $2 AND wilaya_code = $1))",
    )
    .bind(wilaya)
    .bind(commune)
    .fetch_one(db)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(ApiError::field("commune_id", "not_in_wilaya"))
    }
}

/// Update profile fields. Role cannot be changed here.
#[utoipa::path(patch, path = "/me", tag = "me", security(("bearer" = [])), request_body = UpdateMe,
    responses((status = 200, description = "Updated user", body = Me),
              (status = 422, description = "Invalid input", body = crate::error::Problem)))]
async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<UpdateMe>,
) -> ApiResult<Json<Me>> {
    let name = body
        .display_name
        .as_deref()
        .map(validate_display_name)
        .transpose()?;
    if let Some(l) = &body.locale
        && !matches!(l.as_str(), "ar" | "fr")
    {
        return Err(ApiError::field("locale", "unsupported"));
    }
    let loc = body.location.map(|l| l.validate("location")).transpose()?;
    if body.commune_id.is_some() && body.wilaya_code.is_none() {
        return Err(ApiError::field("wilaya_code", "required"));
    }
    if let Some(w) = body.wilaya_code {
        validate_place(&state.db, w, body.commune_id).await?;
    }
    sqlx::query(
        "UPDATE users SET
            display_name = COALESCE($2, display_name),
            locale = COALESCE($3, locale),
            wilaya_code = COALESCE($4, wilaya_code),
            commune_id = CASE WHEN $4::smallint IS NULL THEN commune_id ELSE $5 END,
            location = COALESCE(ST_SetSRID(ST_MakePoint($7, $6), 4326)::geography, location),
            notification_prefs = COALESCE($8, notification_prefs)
         WHERE id = $1",
    )
    .bind(user.id)
    .bind(name)
    .bind(body.locale)
    .bind(body.wilaya_code)
    .bind(body.commune_id)
    .bind(loc.map(|l| l.lat))
    .bind(loc.map(|l| l.lng))
    .bind(body.notification_prefs.map(|p| serde_json::json!(p)))
    .execute(&state.db)
    .await?;
    Ok(Json(load(&state.db, user.id).await?))
}

/// Delete the account (required by Play Store policy). Signs out every
/// device; data is purged after 30 days, and signing in again before then
/// restores the account.
#[utoipa::path(delete, path = "/me", tag = "me", security(("bearer" = [])),
    responses((status = 204, description = "Account scheduled for deletion"),
              (status = 401, description = "Not signed in", body = crate::error::Problem)))]
async fn delete_me(State(state): State<AppState>, user: AuthUser) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE users SET deleted_at = now() WHERE id = $1")
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM devices WHERE user_id = $1")
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
