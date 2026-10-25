//! Writes in-app notifications in the caller's transaction (outbox for push).

use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

/// Notification types, also the i18n keys the app renders.
pub mod kind {
    pub const MANDATE_REQUESTED: &str = "mandate_requested";
    pub const MANDATE_ACCEPTED: &str = "mandate_accepted";
    pub const MANDATE_DECLINED: &str = "mandate_declined";
    pub const MANDATE_ENDED: &str = "mandate_ended";
    pub const LISTING_APPROVED: &str = "listing_approved";
    pub const LISTING_REJECTED: &str = "listing_rejected";
    pub const REQUEST_RECEIVED: &str = "request_received";
    pub const REQUEST_ACCEPTED: &str = "request_accepted";
    pub const REQUEST_REJECTED: &str = "request_rejected";
    pub const REQUEST_CANCELLED: &str = "request_cancelled";
    pub const REQUEST_COMPLETED: &str = "request_completed";
    pub const REVIEW_RECEIVED: &str = "review_received";
    pub const APP_UPDATE_AVAILABLE: &str = "app_update_available";
}

pub async fn send(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    kind: &str,
    payload: Value,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO notifications (id, user_id, type, payload) VALUES ($1, $2, $3, $4)")
        .bind(Uuid::now_v7())
        .bind(user_id)
        .bind(kind)
        .bind(payload)
        .execute(db)
        .await?;
    Ok(())
}
