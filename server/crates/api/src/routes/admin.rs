//! Admin: moderation queue, users, Agent verification, catalogs, stats.
//! Every write is recorded in `audit_log`.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use domain::policy::Action;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgExecutor;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser, Page, Pagination},
    facts,
    notify::{self, kind},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(moderation_queue))
        .routes(routes!(approve_listing))
        .routes(routes!(reject_listing))
        .routes(routes!(list_users))
        .routes(routes!(block_user))
        .routes(routes!(unblock_user))
        .routes(routes!(verify_agent))
        .routes(routes!(upsert_crop_type))
        .routes(routes!(upsert_equipment_type))
        .routes(routes!(admin_stats))
}

async fn audit(
    db: impl PgExecutor<'_>,
    actor: Uuid,
    action: &str,
    entity: &str,
    id: impl ToString,
    data: Value,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO audit_log (actor_id, action, entity, entity_id, data) VALUES ($1, $2, $3, $4, $5)")
        .bind(actor)
        .bind(action)
        .bind(entity)
        .bind(id.to_string())
        .bind(data)
        .execute(db)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------- Moderation

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct QueueItem {
    pub id: Uuid,
    /// `crop`, `land` or `equipment`.
    pub kind: String,
    /// `offer` or `wanted`.
    pub intent: String,
    pub title: String,
    pub description: String,
    pub wilaya_code: i16,
    pub owner_user_id: Uuid,
    pub owner_name: Option<String>,
    pub youtube_video_ids: Vec<String>,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct QueueQuery {
    /// Only this kind: `crop`, `land` or `equipment`.
    pub kind: Option<String>,
}

/// Pending Listings, oldest first.
#[utoipa::path(get, path = "/admin/queue", tag = "admin", security(("bearer" = [])),
    params(QueueQuery, Pagination),
    responses((status = 200, description = "Pending listings", body = Page<QueueItem>),
              (status = 403, description = "Admins only", body = crate::error::Problem)))]
async fn moderation_queue(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<QueueQuery>,
    page: Pagination,
) -> ApiResult<Json<Page<QueueItem>>> {
    facts::require(&user, &Action::ModerateListings)?;
    if let Some(k) = &q.kind
        && !matches!(k.as_str(), "crop" | "land" | "equipment")
    {
        return Err(ApiError::field("kind", "invalid"));
    }
    let limit = page.limit();
    let rows: Vec<QueueItem> = sqlx::query_as(
        "SELECT l.id, l.kind::text AS kind, l.intent::text AS intent, l.title, l.description, l.wilaya_code,
                l.owner_user_id, u.display_name AS owner_name, l.youtube_video_ids, l.updated_at
         FROM listings l JOIN users u ON u.id = l.owner_user_id
         WHERE l.status = 'pending' AND ($1::text IS NULL OR l.kind::text = $1)
           AND ($2::uuid IS NULL OR l.id > $2)
         ORDER BY l.id ASC LIMIT $3",
    )
    .bind(q.kind)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(Page::from_rows(rows, limit, |r| r.id)))
}

async fn moderate(
    state: &AppState,
    user: &AuthUser,
    id: Uuid,
    approve: bool,
    reason: Option<String>,
) -> ApiResult<StatusCode> {
    facts::require(user, &Action::ModerateListings)?;
    let mut tx = state.db.begin().await?;
    let row: Option<(Uuid, Option<Uuid>, String)> = sqlx::query_as(
        "UPDATE listings SET
             status = CASE WHEN $2 THEN 'approved'::moderation ELSE 'rejected'::moderation END,
             approved_at = CASE WHEN $2 THEN now() ELSE approved_at END,
             rejection_reason = $3
         WHERE id = $1 AND status = 'pending'
         RETURNING owner_user_id, farmer_id, title",
    )
    .bind(id)
    .bind(approve)
    .bind(&reason)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((owner, _farmer, title)) = row else {
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM listings WHERE id = $1)")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        return Err(if exists {
            ApiError::Conflict("not_pending")
        } else {
            ApiError::NotFound
        });
    };
    let managers: Vec<Uuid> = sqlx::query_scalar("SELECT listing_managers($1)")
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
    let mut to: Vec<Uuid> = managers;
    if !to.contains(&owner) {
        to.push(owner);
    }
    let (k, action) = if approve {
        (kind::LISTING_APPROVED, "listing.approve")
    } else {
        (kind::LISTING_REJECTED, "listing.reject")
    };
    for u in to {
        notify::send(
            &mut *tx,
            u,
            k,
            json!({ "listing_id": id, "title": title, "reason": reason }),
        )
        .await?;
    }
    audit(
        &mut *tx,
        user.id,
        action,
        "listing",
        id,
        json!({ "reason": reason }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Approve a pending Listing; it becomes visible and its managers are notified.
#[utoipa::path(post, path = "/admin/listings/{id}/approve", tag = "admin", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 204, description = "Approved"),
              (status = 409, description = "`not_pending`", body = crate::error::Problem)))]
async fn approve_listing(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    moderate(&state, &user, id, true, None).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct Rejection {
    /// Shown to the poster, e.g. "Photos do not show the crop".
    pub reason: String,
}

/// Reject a pending Listing with a reason the poster sees.
#[utoipa::path(post, path = "/admin/listings/{id}/reject", tag = "admin", security(("bearer" = [])),
    params(("id" = Uuid, Path)), request_body = Rejection,
    responses((status = 204, description = "Rejected"),
              (status = 409, description = "`not_pending`", body = crate::error::Problem)))]
async fn reject_listing(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<Rejection>,
) -> ApiResult<StatusCode> {
    let reason = body.reason.trim().to_owned();
    if !(3..=500).contains(&reason.chars().count()) {
        return Err(ApiError::field("reason", "length"));
    }
    moderate(&state, &user, id, false, Some(reason)).await
}

// ---------------------------------------------------------------- Users

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdminUserRow {
    pub id: Uuid,
    pub phone: String,
    pub display_name: Option<String>,
    pub role: Option<String>,
    pub wilaya_code: Option<i16>,
    pub is_blocked: bool,
    pub admin_level: i16,
    /// For Agents.
    pub verified: Option<bool>,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UsersQuery {
    /// Name or phone fragment.
    pub q: Option<String>,
    pub role: Option<String>,
    pub blocked: Option<bool>,
}

/// Search users, newest first.
#[utoipa::path(get, path = "/admin/users", tag = "admin", security(("bearer" = [])),
    params(UsersQuery, Pagination),
    responses((status = 200, description = "Users", body = Page<AdminUserRow>)))]
async fn list_users(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<UsersQuery>,
    page: Pagination,
) -> ApiResult<Json<Page<AdminUserRow>>> {
    facts::require(&user, &Action::ManageUsers)?;
    let limit = page.limit();
    let term =
        q.q.as_deref()
            .map(|s| s.trim().replace(['%', '_'], ""))
            .filter(|s| !s.is_empty());
    let pattern = term.as_deref().map(|t| format!("%{t}%"));
    // Phones are stored as +213…; also match the national form people type (0770…).
    let phone_pattern = term
        .as_deref()
        .filter(|t| t.bytes().all(|b| b.is_ascii_digit() || b == b'+'))
        .map(|t| format!("%{}%", t.trim_start_matches('0')));
    let rows: Vec<AdminUserRow> = sqlx::query_as(
        "SELECT u.id, u.phone, u.display_name, u.role::text AS role, u.wilaya_code, u.is_blocked,
                u.admin_level, ap.verified, u.created_at
         FROM users u LEFT JOIN agent_profiles ap ON ap.user_id = u.id
         WHERE u.deleted_at IS NULL
           AND ($1::text IS NULL OR u.display_name ILIKE $1 OR u.phone LIKE $1 OR u.phone LIKE $6)
           AND ($2::text IS NULL OR u.role::text = $2)
           AND ($3::bool IS NULL OR u.is_blocked = $3)
           AND ($4::uuid IS NULL OR u.id < $4)
         ORDER BY u.id DESC LIMIT $5",
    )
    .bind(pattern)
    .bind(q.role)
    .bind(q.blocked)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .bind(phone_pattern)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(Page::from_rows(rows, limit, |r| r.id)))
}

async fn set_blocked(
    state: &AppState,
    user: &AuthUser,
    id: Uuid,
    blocked: bool,
) -> ApiResult<StatusCode> {
    facts::require(user, &Action::ManageUsers)?;
    if id == user.id {
        return Err(ApiError::Conflict("cannot_block_self"));
    }
    let mut tx = state.db.begin().await?;
    // Admins can only be blocked by a super admin.
    let target_level: Option<i16> =
        sqlx::query_scalar("SELECT admin_level FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let target_level = target_level.ok_or(ApiError::NotFound)?;
    if target_level > 0 {
        facts::require(user, &Action::ManageAdmins)?;
    }
    sqlx::query("UPDATE users SET is_blocked = $2 WHERE id = $1")
        .bind(id)
        .bind(blocked)
        .execute(&mut *tx)
        .await?;
    if blocked {
        sqlx::query("UPDATE refresh_tokens SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    audit(
        &mut *tx,
        user.id,
        if blocked {
            "user.block"
        } else {
            "user.unblock"
        },
        "user",
        id,
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Block a user: signs them out and denies every write.
#[utoipa::path(post, path = "/admin/users/{id}/block", tag = "admin", security(("bearer" = [])),
    params(("id" = Uuid, Path)), responses((status = 204, description = "Blocked")))]
async fn block_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    set_blocked(&state, &user, id, true).await
}

/// Unblock a user.
#[utoipa::path(post, path = "/admin/users/{id}/unblock", tag = "admin", security(("bearer" = [])),
    params(("id" = Uuid, Path)), responses((status = 204, description = "Unblocked")))]
async fn unblock_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    set_blocked(&state, &user, id, false).await
}

/// Mark an Agent as verified (badge shown to Farmers).
#[utoipa::path(post, path = "/admin/agents/{id}/verify", tag = "admin", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 204, description = "Verified"),
              (status = 404, description = "No such Agent", body = crate::error::Problem)))]
async fn verify_agent(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    facts::require(&user, &Action::ManageUsers)?;
    let mut tx = state.db.begin().await?;
    let n = sqlx::query("UPDATE agent_profiles SET verified = true WHERE user_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(ApiError::NotFound);
    }
    audit(&mut *tx, user.id, "agent.verify", "user", id, json!({})).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- Catalogs

#[derive(Debug, Deserialize, ToSchema)]
pub struct CatalogEntry {
    /// Stable identifier, e.g. `tomato`. Upserts by key.
    pub key: String,
    pub name_ar: String,
    pub name_fr: String,
    pub emoji: Option<String>,
    #[serde(default)]
    pub sort: i16,
    #[serde(default = "yes")]
    pub active: bool,
}

fn yes() -> bool {
    true
}

async fn upsert(
    state: &AppState,
    user: &AuthUser,
    table: &str,
    e: CatalogEntry,
) -> ApiResult<StatusCode> {
    facts::require(user, &Action::ManageUsers)?;
    let key = e.key.trim();
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
        return Err(ApiError::field("key", "invalid"));
    }
    if e.name_ar.trim().is_empty() || e.name_fr.trim().is_empty() {
        return Err(ApiError::field("name_ar", "required"));
    }
    let mut tx = state.db.begin().await?;
    sqlx::query(&format!(
        "INSERT INTO {table} (key, name_ar, name_fr, emoji, sort, active) VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (key) DO UPDATE SET name_ar = EXCLUDED.name_ar, name_fr = EXCLUDED.name_fr,
             emoji = EXCLUDED.emoji, sort = EXCLUDED.sort, active = EXCLUDED.active"
    ))
    .bind(key)
    .bind(e.name_ar.trim())
    .bind(e.name_fr.trim())
    .bind(&e.emoji)
    .bind(e.sort)
    .bind(e.active)
    .execute(&mut *tx)
    .await?;
    audit(
        &mut *tx,
        user.id,
        "catalog.upsert",
        table,
        key,
        json!({ "active": e.active }),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Create or update a crop type (set `active: false` to hide it).
#[utoipa::path(put, path = "/admin/catalog/crop-types", tag = "admin", security(("bearer" = [])),
    request_body = CatalogEntry, responses((status = 204, description = "Saved")))]
async fn upsert_crop_type(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(e): ApiJson<CatalogEntry>,
) -> ApiResult<StatusCode> {
    upsert(&state, &user, "crop_types", e).await
}

/// Create or update an equipment type.
#[utoipa::path(put, path = "/admin/catalog/equipment-types", tag = "admin", security(("bearer" = [])),
    request_body = CatalogEntry, responses((status = 204, description = "Saved")))]
async fn upsert_equipment_type(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(e): ApiJson<CatalogEntry>,
) -> ApiResult<StatusCode> {
    upsert(&state, &user, "equipment_types", e).await
}

// ---------------------------------------------------------------- Stats

#[derive(Debug, Serialize, ToSchema)]
pub struct Stats {
    /// Users by role (`none` = onboarding not finished).
    pub users_by_role: Value,
    /// Listings by kind and status, e.g. `{"crop": {"approved": 3}}`.
    pub listings: Value,
    pub pending_queue: i64,
    /// Approved Listings per wilaya code.
    pub approved_by_wilaya: Value,
    /// Sign-ups per day for the last 30 days, `[{"day": "2026-10-01", "count": 4}]`.
    pub signups_last_30_days: Value,
    pub requests_by_status: Value,
}

/// Dashboard numbers.
#[utoipa::path(get, path = "/admin/stats", tag = "admin", security(("bearer" = [])),
    responses((status = 200, description = "Stats", body = Stats)))]
async fn admin_stats(State(state): State<AppState>, user: AuthUser) -> ApiResult<Json<Stats>> {
    facts::require(&user, &Action::ModerateListings)?;
    let row: (Value, Value, i64, Value, Value, Value) = sqlx::query_as(
        "SELECT
            (SELECT COALESCE(jsonb_object_agg(r, n), '{}') FROM
                (SELECT COALESCE(role::text, 'none') r, count(*) n FROM users WHERE deleted_at IS NULL GROUP BY 1) x),
            (SELECT COALESCE(jsonb_object_agg(k, s), '{}') FROM
                (SELECT k, jsonb_object_agg(st, n) s FROM
                    (SELECT kind::text k, status::text st, count(*) n FROM listings GROUP BY 1, 2) y GROUP BY k) x),
            (SELECT count(*) FROM listings WHERE status = 'pending'),
            (SELECT COALESCE(jsonb_object_agg(w, n), '{}') FROM
                (SELECT wilaya_code::text w, count(*) n FROM listings WHERE status = 'approved' GROUP BY 1) x),
            (SELECT COALESCE(jsonb_agg(jsonb_build_object('day', d, 'count', n) ORDER BY d), '[]') FROM
                (SELECT created_at::date::text d, count(*) n FROM users
                 WHERE created_at > now() - interval '30 days' GROUP BY 1) x),
            (SELECT COALESCE(jsonb_object_agg(s, n), '{}') FROM
                (SELECT status::text s, count(*) n FROM listing_requests GROUP BY 1) x)",
    )
    .fetch_one(&state.db)
    .await?;
    Ok(Json(Stats {
        users_by_role: row.0,
        listings: row.1,
        pending_queue: row.2,
        approved_by_wilaya: row.3,
        signups_last_30_days: row.4,
        requests_by_status: row.5,
    }))
}
