//! Loads the facts the domain policy needs, and enforces it.

use domain::policy::{self, Action, FarmerFacts, ListingFacts};
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    error::{ApiError, ApiResult},
    extract::AuthUser,
};

/// 403 unless the policy allows `action`.
pub fn require(user: &AuthUser, action: &Action) -> ApiResult<()> {
    if policy::can(&user.actor, action) {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

pub async fn farmer(db: impl PgExecutor<'_>, farmer_id: Uuid) -> ApiResult<FarmerFacts> {
    let row: Option<(Option<Uuid>, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT f.user_id, f.created_by_agent_id,
                (SELECT agent_id FROM mandates m WHERE m.farmer_id = f.id AND m.status = 'active')
         FROM farmer_profiles f WHERE f.id = $1",
    )
    .bind(farmer_id)
    .fetch_optional(db)
    .await?;
    let (user_id, created_by_agent_id, active_agent_id) = row.ok_or(ApiError::NotFound)?;
    Ok(FarmerFacts {
        user_id,
        created_by_agent_id,
        active_agent_id,
    })
}

#[derive(sqlx::FromRow)]
struct ListingRow {
    owner_user_id: Uuid,
    farmer_id: Option<Uuid>,
    user_id: Option<Uuid>,
    created_by_agent_id: Option<Uuid>,
    active_agent_id: Option<Uuid>,
}

pub async fn listing(db: impl PgExecutor<'_>, listing_id: Uuid) -> ApiResult<ListingFacts> {
    let row: Option<ListingRow> = sqlx::query_as(
        "SELECT l.owner_user_id, l.farmer_id, f.user_id, f.created_by_agent_id,
                (SELECT agent_id FROM mandates m WHERE m.farmer_id = l.farmer_id AND m.status = 'active') AS active_agent_id
         FROM listings l LEFT JOIN farmer_profiles f ON f.id = l.farmer_id
         WHERE l.id = $1 AND l.status <> 'archived'",
    )
    .bind(listing_id)
    .fetch_optional(db)
    .await?;
    let r = row.ok_or(ApiError::NotFound)?;
    Ok(ListingFacts {
        owner_user_id: r.owner_user_id,
        farmer: r.farmer_id.map(|_| FarmerFacts {
            user_id: r.user_id,
            created_by_agent_id: r.created_by_agent_id,
            active_agent_id: r.active_agent_id,
        }),
    })
}

/// The Farmer profile linked to a user's own login, if any.
pub async fn own_farmer_id(db: impl PgExecutor<'_>, user_id: Uuid) -> ApiResult<Option<Uuid>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM farmer_profiles WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(db)
            .await?,
    )
}
