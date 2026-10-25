//! RFC 9457 problem+json errors with a stable `code` the UI maps to i18n.

use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    /// Stable machine-readable error code, e.g. `validation_failed`.
    pub code: &'static str,
    pub title: &'static str,
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Per-field validation messages (field name → i18n code).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<FieldError>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct FieldError {
    pub field: String,
    pub code: &'static str,
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("validation failed")]
    Validation(Vec<FieldError>),
    /// The JSON body could not be parsed into the expected shape.
    #[error("invalid body: {0}")]
    InvalidBody(String),
    #[error("not found")]
    NotFound,
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("conflict: {0}")]
    Conflict(&'static str),
    /// Any other status with a specific error code, e.g. `429 otp_cooldown`.
    #[error("{1}")]
    Status(StatusCode, &'static str),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

pub type ApiResult<T> = Result<T, ApiError>;

impl ApiError {
    pub fn field(field: impl Into<String>, code: &'static str) -> Self {
        Self::Validation(vec![FieldError {
            field: field.into(),
            code,
        }])
    }

    fn problem(self) -> Problem {
        if let Self::InvalidBody(detail) = self {
            return Problem {
                code: "invalid_body",
                title: "Invalid request body",
                status: 422,
                detail: Some(detail),
                fields: vec![],
            };
        }
        let (status, code, title, fields) = match self {
            Self::InvalidBody(_) => unreachable!(),
            Self::Validation(f) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                "Validation failed",
                f,
            ),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found", "Not found", vec![]),
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Unauthorized",
                vec![],
            ),
            Self::Forbidden => (StatusCode::FORBIDDEN, "forbidden", "Forbidden", vec![]),
            Self::Conflict(code) => (StatusCode::CONFLICT, code, "Conflict", vec![]),
            Self::Status(status, code) => (
                status,
                code,
                status.canonical_reason().unwrap_or("Error"),
                vec![],
            ),
            Self::Database(sqlx::Error::RowNotFound) => {
                (StatusCode::NOT_FOUND, "not_found", "Not found", vec![])
            }
            Self::Database(e) => {
                tracing::error!(error = %e, "database error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Internal error",
                    vec![],
                )
            }
            Self::Internal(e) => {
                tracing::error!(error = %e, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Internal error",
                    vec![],
                )
            }
        };
        Problem {
            code,
            title,
            status: status.as_u16(),
            detail: None,
            fields,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let p = self.problem();
        let status = StatusCode::from_u16(p.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(p),
        )
            .into_response()
    }
}
