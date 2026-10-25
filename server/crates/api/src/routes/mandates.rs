//! Mandates: a Farmer appoints one Agent to represent them.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain::{
    Role,
    mandate::{MandateAction, MandateStatus},
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser},
    facts,
    notify::{self, kind},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(request_mandate))
        .routes(routes!(my_mandates))
        .routes(routes!(accept_mandate))
        .routes(routes!(decline_mandate))
        .routes(routes!(end_mandate))
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Mandate {
    pub id: Uuid,
    pub farmer_id: Uuid,
    pub farmer_name: String,
    pub agent_id: Uuid,
    pub agent_name: Option<String>,
    #[schema(value_type = String, example = "requested")]
    pub status: String,
    /// For information only; no money moves through the app.
    #[schema(value_type = Option<f64>)]
    pub commission_pct: Option<Decimal>,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub requested_at: time::OffsetDateTime,
}

const SELECT: &str = "
    SELECT m.id, m.farmer_id, f.display_name AS farmer_name, m.agent_id, a.display_name AS agent_name,
           m.status::text AS status, m.commission_pct, m.requested_at
    FROM mandates m JOIN farmer_profiles f ON f.id = m.farmer_id JOIN users a ON a.id = m.agent_id";

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewMandate {
    pub agent_id: Uuid,
    /// 0..=50, optional.
    #[schema(value_type = Option<f64>)]
    pub commission_pct: Option<Decimal>,
}

fn unique_violation(e: &sqlx::Error, constraint: &str) -> bool {
    matches!(e, sqlx::Error::Database(d) if d.constraint() == Some(constraint))
}

/// A Farmer asks an Agent to represent them.
#[utoipa::path(post, path = "/mandates", tag = "mandates", security(("bearer" = [])), request_body = NewMandate,
    responses(
        (status = 201, description = "Requested", body = Mandate),
        (status = 404, description = "No such Agent", body = crate::error::Problem),
        (status = 409, description = "`mandate_already_active` or `mandate_already_requested`", body = crate::error::Problem),
    ))]
async fn request_mandate(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<NewMandate>,
) -> ApiResult<(StatusCode, Json<Mandate>)> {
    let farmer_id = facts::own_farmer_id(&state.db, user.id)
        .await?
        .ok_or(ApiError::Forbidden)?;
    let farmer = facts::farmer(&state.db, farmer_id).await?;
    facts::require(&user, &domain::policy::Action::RequestMandate(&farmer))?;
    if farmer.active_agent_id.is_some() {
        return Err(ApiError::Conflict("mandate_already_active"));
    }
    if let Some(c) = body.commission_pct
        && !(Decimal::ZERO..=Decimal::from(50)).contains(&c)
    {
        return Err(ApiError::field("commission_pct", "out_of_range"));
    }
    let is_agent: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users WHERE id = $1 AND role = 'agent' AND NOT is_blocked AND deleted_at IS NULL)",
    )
    .bind(body.agent_id)
    .fetch_one(&state.db)
    .await?;
    if !is_agent {
        return Err(ApiError::NotFound);
    }

    let mut tx = state.db.begin().await?;
    let id = Uuid::now_v7();
    let res = sqlx::query(
        "INSERT INTO mandates (id, farmer_id, agent_id, commission_pct) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(farmer_id)
    .bind(body.agent_id)
    .bind(body.commission_pct)
    .execute(&mut *tx)
    .await;
    match res {
        Err(e) if unique_violation(&e, "mandates_one_open_request") => {
            return Err(ApiError::Conflict("mandate_already_requested"));
        }
        r => r?,
    };
    notify::send(
        &mut *tx,
        body.agent_id,
        kind::MANDATE_REQUESTED,
        json!({ "mandate_id": id }),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(load(&state, id).await?)))
}

async fn load(state: &AppState, id: Uuid) -> ApiResult<Mandate> {
    Ok(sqlx::query_as(&format!("{SELECT} WHERE m.id = $1"))
        .bind(id)
        .fetch_one(&state.db)
        .await?)
}

/// Mandates where the signed-in user is the Farmer or the Agent, newest first.
#[utoipa::path(get, path = "/mandates/me", tag = "mandates", security(("bearer" = [])),
    responses((status = 200, description = "Mandates", body = Vec<Mandate>)))]
async fn my_mandates(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<Vec<Mandate>>> {
    let rows = sqlx::query_as(&format!(
        "{SELECT} WHERE m.agent_id = $1 OR f.user_id = $1 ORDER BY m.requested_at DESC LIMIT 100"
    ))
    .bind(user.id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

/// Applies a lifecycle action after checking who may take it.
async fn transition(
    state: &AppState,
    user: &AuthUser,
    id: Uuid,
    action: MandateAction,
) -> ApiResult<Mandate> {
    let mut tx = state.db.begin().await?;
    let row: Option<(String, Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT m.status::text, m.agent_id, f.user_id
         FROM mandates m JOIN farmer_profiles f ON f.id = m.farmer_id WHERE m.id = $1 FOR UPDATE OF m",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (status, agent_id, farmer_user) = row.ok_or(ApiError::NotFound)?;
    let is_agent = agent_id == user.id && user.role() == Some(Role::Agent);
    let is_farmer = farmer_user == Some(user.id);
    let allowed = match action {
        MandateAction::Accept | MandateAction::Decline => is_agent,
        MandateAction::End => is_agent || is_farmer,
    };
    if !allowed || user.actor.blocked {
        return Err(ApiError::Forbidden);
    }
    let current = match status.as_str() {
        "requested" => MandateStatus::Requested,
        "active" => MandateStatus::Active,
        "declined" => MandateStatus::Declined,
        _ => MandateStatus::Ended,
    };
    let next = current
        .apply(action)
        .ok_or(ApiError::Conflict("mandate_invalid_transition"))?;
    let (next_str, col) = match next {
        MandateStatus::Active => ("active", "decided_at"),
        MandateStatus::Declined => ("declined", "decided_at"),
        _ => ("ended", "ended_at"),
    };
    let res = sqlx::query(&format!(
        "UPDATE mandates SET status = $2::mandate_status, {col} = now() WHERE id = $1"
    ))
    .bind(id)
    .bind(next_str)
    .execute(&mut *tx)
    .await;
    match res {
        Err(e) if unique_violation(&e, "mandates_one_active_per_farmer") => {
            return Err(ApiError::Conflict("mandate_already_active"));
        }
        r => r?,
    };
    // Tell the other side.
    let (to, k) = match action {
        MandateAction::Accept => (farmer_user, kind::MANDATE_ACCEPTED),
        MandateAction::Decline => (farmer_user, kind::MANDATE_DECLINED),
        MandateAction::End if is_agent => (farmer_user, kind::MANDATE_ENDED),
        MandateAction::End => (Some(agent_id), kind::MANDATE_ENDED),
    };
    if let Some(to) = to {
        notify::send(&mut *tx, to, k, json!({ "mandate_id": id })).await?;
    }
    tx.commit().await?;
    load(state, id).await
}

/// The Agent accepts a Mandate request.
#[utoipa::path(post, path = "/mandates/{id}/accept", tag = "mandates", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "Active", body = Mandate),
              (status = 409, description = "`mandate_already_active` or `mandate_invalid_transition`", body = crate::error::Problem)))]
async fn accept_mandate(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Mandate>> {
    Ok(Json(
        transition(&state, &user, id, MandateAction::Accept).await?,
    ))
}

/// The Agent declines a Mandate request.
#[utoipa::path(post, path = "/mandates/{id}/decline", tag = "mandates", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "Declined", body = Mandate),
              (status = 409, description = "`mandate_invalid_transition`", body = crate::error::Problem)))]
async fn decline_mandate(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Mandate>> {
    Ok(Json(
        transition(&state, &user, id, MandateAction::Decline).await?,
    ))
}

/// The Farmer or Agent ends a Mandate (or the Farmer withdraws a request).
/// Listings stay with the Farmer; the Agent loses access.
#[utoipa::path(post, path = "/mandates/{id}/end", tag = "mandates", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "Ended", body = Mandate),
              (status = 409, description = "`mandate_invalid_transition`", body = crate::error::Problem)))]
async fn end_mandate(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Mandate>> {
    Ok(Json(
        transition(&state, &user, id, MandateAction::End).await?,
    ))
}
