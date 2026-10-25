//! In-app notification inbox, push device registration, and knowledge posts.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use domain::policy::Action;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser, Page, Pagination},
    facts,
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_notifications))
        .routes(routes!(unread_count))
        .routes(routes!(mark_read))
        .routes(routes!(register_device))
        .routes(routes!(remove_device))
        .routes(routes!(list_knowledge, create_knowledge))
        .routes(routes!(verify_knowledge))
}

// ---------------------------------------------------------------- Notifications

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Notification {
    pub id: Uuid,
    /// i18n key, e.g. `request_accepted`.
    #[sqlx(rename = "type")]
    #[serde(rename = "type")]
    pub kind: String,
    /// Parameters for the message and the link target (ids).
    #[schema(value_type = Object)]
    pub payload: Value,
    pub read: bool,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// The signed-in user's notifications, newest first.
#[utoipa::path(get, path = "/notifications", tag = "notifications", security(("bearer" = [])),
    params(Pagination),
    responses((status = 200, description = "Notifications", body = Page<Notification>)))]
async fn list_notifications(
    State(state): State<AppState>,
    user: AuthUser,
    page: Pagination,
) -> ApiResult<Json<Page<Notification>>> {
    let limit = page.limit();
    let rows: Vec<Notification> = sqlx::query_as(
        "SELECT id, type, payload, read_at IS NOT NULL AS read, created_at FROM notifications
         WHERE user_id = $1 AND ($2::uuid IS NULL OR id < $2) ORDER BY id DESC LIMIT $3",
    )
    .bind(user.id)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(Page::from_rows(rows, limit, |n| n.id)))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UnreadCount {
    pub unread: i64,
}

/// Badge count.
#[utoipa::path(get, path = "/notifications/unread-count", tag = "notifications", security(("bearer" = [])),
    responses((status = 200, description = "Unread count", body = UnreadCount)))]
async fn unread_count(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<UnreadCount>> {
    let unread = sqlx::query_scalar(
        "SELECT count(*) FROM notifications WHERE user_id = $1 AND read_at IS NULL",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(UnreadCount { unread }))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MarkRead {
    /// Mark these as read; omit to mark everything read.
    pub ids: Option<Vec<Uuid>>,
}

/// Mark notifications read.
#[utoipa::path(post, path = "/notifications/read", tag = "notifications", security(("bearer" = [])),
    request_body = MarkRead, responses((status = 204, description = "Done")))]
async fn mark_read(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<MarkRead>,
) -> ApiResult<StatusCode> {
    sqlx::query(
        "UPDATE notifications SET read_at = now()
         WHERE user_id = $1 AND read_at IS NULL AND ($2::uuid[] IS NULL OR id = ANY($2))",
    )
    .bind(user.id)
    .bind(body.ids)
    .execute(&state.db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- Devices

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewDevice {
    pub fcm_token: String,
    /// `android` or `ios`.
    pub platform: String,
    pub app_version: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Device {
    pub id: Uuid,
}

/// Register (or refresh) this device's push token. A token moves to the
/// latest user who registers it.
#[utoipa::path(post, path = "/devices", tag = "notifications", security(("bearer" = [])),
    request_body = NewDevice, responses((status = 200, description = "Registered", body = Device)))]
async fn register_device(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<NewDevice>,
) -> ApiResult<Json<Device>> {
    if !matches!(body.platform.as_str(), "android" | "ios") {
        return Err(ApiError::field("platform", "invalid"));
    }
    let token = body.fcm_token.trim();
    if token.is_empty() || token.len() > 4096 {
        return Err(ApiError::field("fcm_token", "invalid"));
    }
    let id = sqlx::query_scalar(
        "INSERT INTO devices (id, user_id, platform, fcm_token, app_version) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (fcm_token) DO UPDATE SET user_id = EXCLUDED.user_id, platform = EXCLUDED.platform,
             app_version = EXCLUDED.app_version, last_seen_at = now()
         RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(user.id)
    .bind(&body.platform)
    .bind(token)
    .bind(&body.app_version)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(Device { id }))
}

/// Stop pushes to a device (e.g. on logout).
#[utoipa::path(delete, path = "/devices/{id}", tag = "notifications", security(("bearer" = [])),
    params(("id" = Uuid, Path)), responses((status = 204, description = "Removed")))]
async fn remove_device(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    sqlx::query("DELETE FROM devices WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- Knowledge

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct KnowledgePost {
    pub id: Uuid,
    pub author_name: Option<String>,
    pub topic: String,
    pub content: String,
    pub verified: bool,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct KnowledgeQuery {
    pub topic: Option<String>,
    /// Free-text search.
    pub q: Option<String>,
}

/// Verified local farming knowledge, newest first.
#[utoipa::path(get, path = "/knowledge", tag = "knowledge", security(()),
    params(KnowledgeQuery, Pagination),
    responses((status = 200, description = "Posts", body = Page<KnowledgePost>)))]
async fn list_knowledge(
    State(state): State<AppState>,
    Query(q): Query<KnowledgeQuery>,
    page: Pagination,
) -> ApiResult<Json<Page<KnowledgePost>>> {
    let limit = page.limit();
    let rows: Vec<KnowledgePost> = sqlx::query_as(
        "SELECT k.id, u.display_name AS author_name, k.topic, k.content, k.verified, k.created_at
         FROM knowledge_posts k LEFT JOIN users u ON u.id = k.author_id
         WHERE k.verified AND ($1::text IS NULL OR k.topic = $1)
           AND ($2::text IS NULL OR k.search @@ websearch_to_tsquery('simple', immutable_unaccent($2)))
           AND ($3::uuid IS NULL OR k.id < $3)
         ORDER BY k.id DESC LIMIT $4",
    )
    .bind(q.topic)
    .bind(q.q)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(Page::from_rows(rows, limit, |k| k.id)))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewKnowledge {
    pub topic: String,
    pub content: String,
}

/// Share a tip; it appears once an Admin verifies it.
#[utoipa::path(post, path = "/knowledge", tag = "knowledge", security(("bearer" = [])),
    request_body = NewKnowledge, responses((status = 201, description = "Submitted", body = KnowledgePost)))]
async fn create_knowledge(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<NewKnowledge>,
) -> ApiResult<(StatusCode, Json<KnowledgePost>)> {
    if user.actor.blocked || user.role().is_none() {
        return Err(ApiError::Forbidden);
    }
    let topic = body.topic.trim();
    let content = body.content.trim();
    if !(2..=60).contains(&topic.chars().count()) {
        return Err(ApiError::field("topic", "length"));
    }
    if !(10..=10_000).contains(&content.chars().count()) {
        return Err(ApiError::field("content", "length"));
    }
    let post: KnowledgePost = sqlx::query_as(
        "WITH k AS (INSERT INTO knowledge_posts (id, author_id, topic, content) VALUES ($1, $2, $3, $4) RETURNING *)
         SELECT k.id, u.display_name AS author_name, k.topic, k.content, k.verified, k.created_at
         FROM k LEFT JOIN users u ON u.id = k.author_id",
    )
    .bind(Uuid::now_v7())
    .bind(user.id)
    .bind(topic)
    .bind(content)
    .fetch_one(&state.db)
    .await?;
    Ok((StatusCode::CREATED, Json(post)))
}

/// Admin: publish a submitted tip.
#[utoipa::path(post, path = "/admin/knowledge/{id}/verify", tag = "admin", security(("bearer" = [])),
    params(("id" = Uuid, Path)), responses((status = 204, description = "Verified")))]
async fn verify_knowledge(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    facts::require(&user, &Action::ModerateListings)?;
    let n = sqlx::query("UPDATE knowledge_posts SET verified = true WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?
        .rows_affected();
    if n == 0 {
        Err(ApiError::NotFound)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
