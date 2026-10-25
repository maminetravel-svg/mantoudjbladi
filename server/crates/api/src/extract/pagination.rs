use axum::{extract::FromRequestParts, http::request::Parts};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::error::ApiError;

pub const MAX_LIMIT: i64 = 50;
const DEFAULT_LIMIT: i64 = 20;

/// Cursor pagination: `?cursor=<opaque>&limit=<1..=50>`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Pagination {
    pub cursor: Option<String>,
    pub limit: Option<i64>,
}

impl Pagination {
    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(DEFAULT_LIMIT)
    }

    /// Cursor for keyset pagination over UUIDv7 ids (newest first).
    pub fn cursor_id(&self) -> Result<Option<uuid::Uuid>, ApiError> {
        self.cursor
            .as_deref()
            .map(|c| c.parse().map_err(|_| ApiError::field("cursor", "invalid")))
            .transpose()
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Pagination {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let axum::extract::Query(p) =
            axum::extract::Query::<Pagination>::from_request_parts(parts, state)
                .await
                .map_err(|_| ApiError::field("query", "invalid"))?;
        if let Some(l) = p.limit
            && !(1..=MAX_LIMIT).contains(&l)
        {
            return Err(ApiError::field("limit", "out_of_range"));
        }
        Ok(p)
    }
}

impl<T> Page<T> {
    /// Builds a page from `limit + 1` fetched rows, using `id` for the cursor.
    pub fn from_rows(mut rows: Vec<T>, limit: i64, id: impl Fn(&T) -> uuid::Uuid) -> Self {
        let next_cursor = if rows.len() as i64 > limit {
            rows.truncate(limit as usize);
            rows.last().map(|r| id(r).to_string())
        } else {
            None
        };
        Page {
            items: rows,
            next_cursor,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Pass as `cursor` to fetch the next page; absent on the last page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}
