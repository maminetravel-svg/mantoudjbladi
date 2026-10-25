use axum::{extract::FromRequestParts, http::request::Parts};
use domain::{Role, policy::Actor};
use uuid::Uuid;

use crate::{AppState, error::ApiError};

/// The signed-in, non-deleted user. Rejects with 401 otherwise, and 403
/// `account_blocked` for writes by blocked users is left to the policy.
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub id: Uuid,
    pub actor: Actor,
}

impl AuthUser {
    pub fn role(&self) -> Option<Role> {
        self.actor.role
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(ApiError::Unauthorized)?;
        let claims = state
            .tokens
            .verify_access(token)
            .ok_or(ApiError::Unauthorized)?;

        let row: Option<(Option<String>, i16, bool)> = sqlx::query_as(
            "SELECT role::text, admin_level, is_blocked FROM users WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(claims.sub)
        .fetch_optional(&state.db)
        .await?;
        let (role, admin_level, blocked) = row.ok_or(ApiError::Unauthorized)?;
        Ok(AuthUser {
            id: claims.sub,
            actor: Actor {
                user_id: claims.sub,
                role: role.as_deref().and_then(Role::parse),
                admin_level: admin_level as u8,
                blocked,
            },
        })
    }
}
