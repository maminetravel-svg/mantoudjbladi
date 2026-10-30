//! App distribution: latest version check, signed APK releases, public stats
//! for the website.

use axum::{
    Json,
    extract::{DefaultBodyLimit, Multipart, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Redirect},
};
use domain::policy::Action;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::AuthUser,
    facts,
};

const MAX_APK_BYTES: usize = 200 * 1024 * 1024;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(app_version))
        .routes(routes!(latest_apk))
        .routes(routes!(public_stats))
}

/// Upload route: big body, long timeout. Merged outside the default timeout.
pub fn upload_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_release))
        .layer(DefaultBodyLimit::max(MAX_APK_BYTES + 64 * 1024))
        .layer(tower_http::timeout::TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            std::time::Duration::from_secs(600),
        ))
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Release {
    pub version_code: i32,
    pub version_name: String,
    pub min_supported_code: i32,
    pub sha256: String,
    pub notes_ar: String,
    pub notes_fr: String,
    #[sqlx(skip)]
    pub apk_url: String,
    #[serde(skip)]
    pub apk_key: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VersionInfo {
    /// `null` when no release exists yet.
    pub latest: Option<Release>,
    /// The caller's build is older than the latest release.
    pub update_available: bool,
    /// The caller's build is below `min_supported_code`: block the app until updated.
    pub update_required: bool,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct VersionQuery {
    /// Only `android` for now.
    pub platform: String,
    /// The caller's `versionCode`.
    pub code: i32,
}

async fn latest(state: &AppState) -> ApiResult<Option<Release>> {
    let row: Option<Release> = sqlx::query_as(
        "SELECT version_code, version_name, min_supported_code, sha256, notes_ar, notes_fr, apk_key
         FROM app_releases ORDER BY version_code DESC LIMIT 1",
    )
    .fetch_optional(&state.db)
    .await?;
    Ok(row.map(|mut r| {
        r.apk_url = state.media.public_url(&r.apk_key);
        r
    }))
}

/// Is there a newer app build?
#[utoipa::path(get, path = "/app/version", tag = "app", security(()),
    params(VersionQuery),
    responses(
        (status = 200, description = "Latest release and what the caller should do", body = VersionInfo),
        (status = 422, description = "Unknown platform", body = crate::error::Problem),
    ))]
async fn app_version(
    State(state): State<AppState>,
    Query(q): Query<VersionQuery>,
) -> ApiResult<impl IntoResponse> {
    if q.platform != "android" {
        return Err(ApiError::field("platform", "unsupported"));
    }
    let latest = latest(&state).await?;
    let (available, required) = latest.as_ref().map_or((false, false), |r| {
        (q.code < r.version_code, q.code < r.min_supported_code)
    });
    Ok((
        [(header::CACHE_CONTROL, "public, max-age=300")],
        Json(VersionInfo {
            latest,
            update_available: available,
            update_required: required,
        }),
    ))
}

/// Redirects to the newest signed APK.
#[utoipa::path(get, path = "/app/apk/latest", tag = "app", security(()),
    responses(
        (status = 302, description = "Redirect to the APK file"),
        (status = 404, description = "No release yet", body = crate::error::Problem),
    ))]
async fn latest_apk(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let r = latest(&state).await?.ok_or(ApiError::NotFound)?;
    Ok((
        [(header::CACHE_CONTROL, "public, max-age=300")],
        Redirect::to(&r.apk_url),
    ))
}

#[derive(ToSchema)]
#[allow(dead_code)]
struct ReleaseUpload {
    version_code: i32,
    version_name: String,
    min_supported_code: i32,
    #[schema(default = "")]
    notes_ar: Option<String>,
    #[schema(default = "")]
    notes_fr: Option<String>,
    #[schema(value_type = String, format = Binary)]
    apk: Vec<u8>,
}

/// Publish a signed APK. Super-admins, or CI with the `RELEASE_UPLOAD_TOKEN` bearer.
#[utoipa::path(post, path = "/admin/releases", tag = "admin", security(("bearer" = [])),
    request_body(content = inline(ReleaseUpload), content_type = "multipart/form-data"),
    responses(
        (status = 201, description = "Release stored", body = Release),
        (status = 409, description = "version_code already released", body = crate::error::Problem),
        (status = 422, description = "Missing or invalid fields", body = crate::error::Problem),
    ))]
async fn create_release(
    State(state): State<AppState>,
    headers: http::HeaderMap,
    user: Result<AuthUser, ApiError>,
    mut form: Multipart,
) -> ApiResult<(StatusCode, Json<Release>)> {
    let bearer = headers
        .get(http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let ci = matches!((bearer, &state.config.release_token), (Some(b), Some(t))
        if bool::from(subtle::ConstantTimeEq::ct_eq(b.as_bytes(), t.as_bytes())));
    if !ci {
        facts::require(&user?, &Action::ManageAdmins)?;
    }
    let mut fields = std::collections::HashMap::new();
    let mut apk = None;
    while let Some(field) = form
        .next_field()
        .await
        .map_err(|e| ApiError::InvalidBody(e.to_string()))?
    {
        let name = field.name().unwrap_or_default().to_owned();
        if name == "apk" {
            let bytes = field
                .bytes()
                .await
                .map_err(|e| ApiError::InvalidBody(e.to_string()))?;
            apk = Some(bytes);
        } else {
            let text = field
                .text()
                .await
                .map_err(|e| ApiError::InvalidBody(e.to_string()))?;
            fields.insert(name, text);
        }
    }
    let int = |f: &str| -> ApiResult<i32> {
        fields
            .get(f)
            .and_then(|v| v.trim().parse().ok())
            .filter(|n: &i32| *n > 0)
            .ok_or_else(|| ApiError::field(f, "required"))
    };
    let version_code = int("version_code")?;
    let min_supported_code = int("min_supported_code")?;
    if min_supported_code > version_code {
        return Err(ApiError::field("min_supported_code", "out_of_range"));
    }
    let version_name = fields
        .get("version_name")
        .map(|s| s.trim().to_owned())
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 32
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
        })
        .ok_or_else(|| ApiError::field("version_name", "invalid"))?;
    let apk = apk
        .filter(|b| b.starts_with(b"PK\x03\x04"))
        .ok_or_else(|| ApiError::field("apk", "invalid"))?;

    let sha256 = hex::encode(Sha256::digest(&apk));
    let apk_key = format!("apk/mantoudj-bladi-{version_name}-{version_code}.apk");

    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM app_releases WHERE version_code = $1)")
            .bind(version_code)
            .fetch_one(&state.db)
            .await?;
    if exists {
        return Err(ApiError::Conflict("version_exists"));
    }
    state
        .media
        .put(&apk_key, apk, "application/vnd.android.package-archive")
        .await
        .map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))?;

    let notes = |f: &str| fields.get(f).cloned().unwrap_or_default();
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "INSERT INTO app_releases (version_code, version_name, apk_key, sha256, min_supported_code, notes_ar, notes_fr)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(version_code)
    .bind(&version_name)
    .bind(&apk_key)
    .bind(&sha256)
    .bind(min_supported_code)
    .bind(notes("notes_ar"))
    .bind(notes("notes_fr"))
    .execute(&mut *tx)
    .await?;
    // Broadcast to every user with a device; the dispatcher pushes it.
    let users: Vec<uuid::Uuid> = sqlx::query_scalar(
        "SELECT u.id FROM users u WHERE u.deleted_at IS NULL
         AND EXISTS (SELECT 1 FROM devices d WHERE d.user_id = u.id)",
    )
    .fetch_all(&mut *tx)
    .await?;
    let ids: Vec<uuid::Uuid> = users.iter().map(|_| uuid::Uuid::now_v7()).collect();
    sqlx::query(
        "INSERT INTO notifications (id, user_id, type, payload)
         SELECT id, user_id, 'app_update_available', $3 FROM UNNEST($1::uuid[], $2::uuid[]) AS t(id, user_id)",
    )
    .bind(&ids)
    .bind(&users)
    .bind(json!({ "version_name": version_name, "version_code": version_code }))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(Release {
            version_code,
            version_name,
            min_supported_code,
            apk_url: state.media.public_url(&apk_key),
            sha256,
            notes_ar: notes("notes_ar"),
            notes_fr: notes("notes_fr"),
            apk_key,
        }),
    ))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PublicStats {
    /// Approved Listings per wilaya code, e.g. `{"9": 12}`.
    pub listings_by_wilaya: Value,
    pub approved_listings: i64,
    pub farmers: i64,
    pub agents: i64,
}

/// Public counters for the website (cached for an hour).
#[utoipa::path(get, path = "/stats/public", tag = "app", security(()),
    responses((status = 200, description = "Public counters", body = PublicStats)))]
async fn public_stats(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let row: (Value, i64, i64, i64) = sqlx::query_as(
        "SELECT
            (SELECT COALESCE(jsonb_object_agg(w, n), '{}') FROM
                (SELECT wilaya_code::text w, count(*) n FROM listings WHERE status = 'approved' GROUP BY 1) x),
            (SELECT count(*) FROM listings WHERE status = 'approved'),
            (SELECT count(*) FROM farmer_profiles),
            (SELECT count(*) FROM users WHERE role = 'agent' AND deleted_at IS NULL)",
    )
    .fetch_one(&state.db)
    .await?;
    Ok((
        [(header::CACHE_CONTROL, "public, max-age=3600")],
        Json(PublicStats {
            listings_by_wilaya: row.0,
            approved_listings: row.1,
            farmers: row.2,
            agents: row.3,
        }),
    ))
}
