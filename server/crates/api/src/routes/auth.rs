//! Sign-in: phone OTP (primary), Google (optional, always linked to a phone),
//! refresh-token rotation, logout and onboarding.

use std::net::SocketAddr;

use axum::{
    Extension, Json,
    extract::{ConnectInfo, State},
    http::StatusCode,
};
use domain::{Role, phone::normalize_dz_mobile};
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};
use time::{Duration, OffsetDateTime};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    auth::{
        otp,
        tokens::{self, ACCESS_TTL_SECS, REFRESH_TTL_DAYS},
    },
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser},
    routes::me::{self, LatLng, Me},
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(request_otp))
        .routes(routes!(verify_otp))
        .routes(routes!(google))
        .routes(routes!(refresh))
        .routes(routes!(logout))
        .routes(routes!(onboarding))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Access token lifetime in seconds.
    pub expires_in: i64,
    /// True until the user has picked a role in onboarding.
    pub needs_onboarding: bool,
    pub user: Me,
}

async fn start_session(
    state: &AppState,
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    family_id: Option<Uuid>,
    device_id: Option<&str>,
) -> ApiResult<(Session, Uuid)> {
    let (refresh, hash) = tokens::new_refresh_token();
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO refresh_tokens (id, family_id, user_id, token_hash, device_id, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(family_id.unwrap_or_else(Uuid::now_v7))
    .bind(user_id)
    .bind(hash)
    .bind(device_id)
    .bind(OffsetDateTime::now_utc() + Duration::days(REFRESH_TTL_DAYS))
    .execute(&mut **tx)
    .await?;
    let user = me::load(&mut **tx, user_id).await?;
    let session = Session {
        access_token: state.tokens.issue_access(user_id),
        refresh_token: refresh,
        expires_in: ACCESS_TTL_SECS,
        needs_onboarding: user.role.0.is_none(),
        user,
    };
    Ok((session, id))
}

fn phone(input: &str) -> ApiResult<String> {
    normalize_dz_mobile(input).ok_or_else(|| ApiError::field("phone", "invalid_phone"))
}

// ---------------------------------------------------------------- OTP

#[derive(Debug, Deserialize, ToSchema)]
pub struct OtpRequest {
    /// Algerian mobile number in any common format, e.g. `0550 12 34 56`.
    pub phone: String,
    /// Language of the SMS, `ar` (default) or `fr`.
    pub locale: Option<String>,
}

/// Send a 6-digit code by SMS. Always 202 for a valid number, whether or not
/// an account exists.
#[utoipa::path(post, path = "/auth/otp/request", tag = "auth", security(()), request_body = OtpRequest,
    responses(
        (status = 202, description = "Code sent"),
        (status = 422, description = "Invalid phone", body = crate::error::Problem),
        (status = 429, description = "`otp_cooldown` or `otp_hourly_limit`", body = crate::error::Problem),
    ))]
async fn request_otp(
    State(state): State<AppState>,
    connect: Option<Extension<ConnectInfo<SocketAddr>>>,
    ApiJson(body): ApiJson<OtpRequest>,
) -> ApiResult<StatusCode> {
    let phone = phone(&body.phone)?;
    let (recent, last_age): (i64, Option<f64>) = sqlx::query_as(
        "SELECT count(*), EXTRACT(EPOCH FROM now() - max(created_at))::float8
         FROM otp_challenges WHERE phone = $1 AND created_at > now() - interval '1 hour'",
    )
    .bind(&phone)
    .fetch_one(&state.db)
    .await?;
    if last_age.is_some_and(|age| age < otp::RESEND_COOLDOWN_SECS as f64) {
        return Err(ApiError::Status(
            StatusCode::TOO_MANY_REQUESTS,
            "otp_cooldown",
        ));
    }
    if recent >= otp::MAX_PER_PHONE_PER_HOUR {
        return Err(ApiError::Status(
            StatusCode::TOO_MANY_REQUESTS,
            "otp_hourly_limit",
        ));
    }

    let code = otp::generate_code();
    sqlx::query(
        "INSERT INTO otp_challenges (id, phone, code_hash, expires_at, ip)
         VALUES ($1, $2, $3, now() + make_interval(secs => $4), $5)",
    )
    .bind(Uuid::now_v7())
    .bind(&phone)
    .bind(otp::hash_code(&state.config.jwt_secret, &phone, &code))
    .bind(otp::CODE_TTL_SECS as f64)
    .bind(connect.map(|c| sqlx::types::ipnetwork::IpNetwork::from(c.0.0.ip())))
    .execute(&state.db)
    .await?;

    let text = otp::sms_text(body.locale.as_deref().unwrap_or("ar"), &code);
    state.sms.send(&phone, &text).await.map_err(|e| {
        tracing::error!(error = %e, "sending OTP failed");
        ApiError::Status(StatusCode::SERVICE_UNAVAILABLE, "sms_unavailable")
    })?;
    Ok(StatusCode::ACCEPTED)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct OtpVerify {
    pub phone: String,
    pub code: String,
    /// Stable per-install ID, used to list and revoke sessions.
    pub device_id: Option<String>,
    /// When finishing a Google sign-in that needed a phone, links that Google account.
    pub google_id_token: Option<String>,
}

/// Check the code and sign in, creating the account on first use.
#[utoipa::path(post, path = "/auth/otp/verify", tag = "auth", security(()), request_body = OtpVerify,
    responses(
        (status = 200, description = "Signed in", body = Session),
        (status = 401, description = "`otp_invalid` or `otp_expired`", body = crate::error::Problem),
        (status = 409, description = "`google_already_linked`", body = crate::error::Problem),
        (status = 429, description = "`otp_locked` after too many attempts", body = crate::error::Problem),
    ))]
async fn verify_otp(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<OtpVerify>,
) -> ApiResult<Json<Session>> {
    let phone = phone(&body.phone)?;
    let google = match &body.google_id_token {
        Some(t) => Some(
            state
                .google
                .verify(t)
                .await
                .map_err(|_| ApiError::Status(StatusCode::UNAUTHORIZED, "google_invalid"))?,
        ),
        None => None,
    };
    let mut tx = state.db.begin().await?;

    let challenge: Option<(Uuid, String, i16, bool)> = sqlx::query_as(
        "SELECT id, code_hash, attempts, expires_at < now()
         FROM otp_challenges WHERE phone = $1 AND consumed_at IS NULL
         ORDER BY created_at DESC LIMIT 1 FOR UPDATE",
    )
    .bind(&phone)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((challenge_id, hash, attempts, expired)) = challenge else {
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED, "otp_invalid"));
    };
    if attempts >= otp::MAX_ATTEMPTS {
        return Err(ApiError::Status(
            StatusCode::TOO_MANY_REQUESTS,
            "otp_locked",
        ));
    }
    if expired {
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED, "otp_expired"));
    }
    if !otp::verify_code(&state.config.jwt_secret, &phone, body.code.trim(), &hash) {
        sqlx::query("UPDATE otp_challenges SET attempts = attempts + 1 WHERE id = $1")
            .bind(challenge_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED, "otp_invalid"));
    }
    sqlx::query("UPDATE otp_challenges SET consumed_at = now() WHERE id = $1")
        .bind(challenge_id)
        .execute(&mut *tx)
        .await?;

    // New sign-ups can be paused; existing accounts still sign in.
    if !state
        .flags
        .enabled(&state.db, crate::flags::REGISTRATIONS_ENABLED)
        .await
    {
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE phone = $1)")
                .bind(&phone)
                .fetch_one(&mut *tx)
                .await?;
        if !exists {
            return Err(ApiError::Status(
                StatusCode::FORBIDDEN,
                "registrations_closed",
            ));
        }
    }

    // Find or create the account; signing in restores a deleted one.
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (id, phone) VALUES ($1, $2)
         ON CONFLICT (phone) DO UPDATE SET deleted_at = NULL
         RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(&phone)
    .fetch_one(&mut *tx)
    .await?;

    if let Some(g) = google {
        let linked = sqlx::query(
            "UPDATE users SET google_sub = $2, display_name = COALESCE(display_name, $3)
             WHERE id = $1 AND (google_sub IS NULL OR google_sub = $2)",
        )
        .bind(user_id)
        .bind(&g.sub)
        .bind(&g.name)
        .execute(&mut *tx)
        .await;
        match linked {
            Ok(r) if r.rows_affected() == 1 => {}
            // Either this phone has another Google account, or the Google account another phone.
            Ok(_) | Err(sqlx::Error::Database(_)) => {
                return Err(ApiError::Conflict("google_already_linked"));
            }
            Err(e) => return Err(e.into()),
        }
    }

    let (session, _) =
        start_session(&state, &mut tx, user_id, None, body.device_id.as_deref()).await?;
    tx.commit().await?;
    Ok(Json(session))
}

// ---------------------------------------------------------------- Google

#[derive(Debug, Deserialize, ToSchema)]
pub struct GoogleSignIn {
    /// ID token from Android Credential Manager.
    pub id_token: String,
    pub device_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GoogleSignInResult {
    /// True when no account is linked yet: verify a phone by OTP and pass the
    /// same `id_token` as `google_id_token` to `/auth/otp/verify`.
    pub needs_phone: bool,
    pub session: Option<Session>,
}

/// Sign in with Google. Every account needs a verified phone, so a new
/// Google account must be linked through OTP first.
#[utoipa::path(post, path = "/auth/google", tag = "auth", security(()), request_body = GoogleSignIn,
    responses(
        (status = 200, description = "Signed in, or a phone is needed", body = GoogleSignInResult),
        (status = 401, description = "`google_invalid`", body = crate::error::Problem),
    ))]
async fn google(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<GoogleSignIn>,
) -> ApiResult<Json<GoogleSignInResult>> {
    let identity = state
        .google
        .verify(&body.id_token)
        .await
        .map_err(|_| ApiError::Status(StatusCode::UNAUTHORIZED, "google_invalid"))?;
    let mut tx = state.db.begin().await?;
    let user_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE google_sub = $1 AND deleted_at IS NULL")
            .bind(&identity.sub)
            .fetch_optional(&mut *tx)
            .await?;
    let Some(user_id) = user_id else {
        return Ok(Json(GoogleSignInResult {
            needs_phone: true,
            session: None,
        }));
    };
    let (session, _) =
        start_session(&state, &mut tx, user_id, None, body.device_id.as_deref()).await?;
    tx.commit().await?;
    Ok(Json(GoogleSignInResult {
        needs_phone: false,
        session: Some(session),
    }))
}

// ---------------------------------------------------------------- Tokens

#[derive(Debug, Deserialize, ToSchema)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

/// Swap a refresh token for a new pair. Reusing an already-rotated token
/// revokes every session in its family (likely theft).
#[utoipa::path(post, path = "/auth/refresh", tag = "auth", security(()), request_body = RefreshRequest,
    responses(
        (status = 200, description = "New tokens", body = Session),
        (status = 401, description = "`refresh_invalid` or `refresh_reused`", body = crate::error::Problem),
    ))]
async fn refresh(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<RefreshRequest>,
) -> ApiResult<Json<Session>> {
    let mut tx = state.db.begin().await?;
    let row: Option<(Uuid, Uuid, Uuid, Option<String>, bool, bool)> = sqlx::query_as(
        "SELECT t.id, t.family_id, t.user_id, t.device_id, t.revoked_at IS NOT NULL,
                t.expires_at < now() OR u.deleted_at IS NOT NULL
         FROM refresh_tokens t JOIN users u ON u.id = t.user_id
         WHERE t.token_hash = $1 FOR UPDATE OF t",
    )
    .bind(tokens::hash_refresh(&body.refresh_token))
    .fetch_optional(&mut *tx)
    .await?;
    let Some((id, family, user_id, device, revoked, expired)) = row else {
        return Err(ApiError::Status(
            StatusCode::UNAUTHORIZED,
            "refresh_invalid",
        ));
    };
    if revoked {
        sqlx::query("UPDATE refresh_tokens SET revoked_at = now() WHERE family_id = $1 AND revoked_at IS NULL")
            .bind(family)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        tracing::warn!(%user_id, %family, "refresh token reuse detected; family revoked");
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED, "refresh_reused"));
    }
    if expired {
        return Err(ApiError::Status(
            StatusCode::UNAUTHORIZED,
            "refresh_invalid",
        ));
    }
    let (session, new_id) =
        start_session(&state, &mut tx, user_id, Some(family), device.as_deref()).await?;
    sqlx::query("UPDATE refresh_tokens SET revoked_at = now(), replaced_by = $2 WHERE id = $1")
        .bind(id)
        .bind(new_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(session))
}

/// Sign out this device.
#[utoipa::path(post, path = "/auth/logout", tag = "auth", security(()), request_body = RefreshRequest,
    responses((status = 204, description = "Signed out")))]
async fn logout(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<RefreshRequest>,
) -> ApiResult<StatusCode> {
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = now() WHERE token_hash = $1 AND revoked_at IS NULL",
    )
    .bind(tokens::hash_refresh(&body.refresh_token))
    .execute(&state.db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------- Onboarding

#[derive(Debug, Deserialize, ToSchema)]
pub struct Onboarding {
    pub role: Role,
    pub display_name: String,
    pub wilaya_code: i16,
    pub commune_id: Option<i32>,
    pub location: Option<LatLng>,
}

/// Pick a role (once) and fill in the basic profile. Farmers get a Farmer
/// profile; Agents an Agent profile.
#[utoipa::path(post, path = "/auth/onboarding", tag = "auth", security(("bearer" = [])), request_body = Onboarding,
    responses(
        (status = 200, description = "Profile complete", body = Me),
        (status = 409, description = "`already_onboarded`", body = crate::error::Problem),
        (status = 422, description = "Invalid input", body = crate::error::Problem),
    ))]
async fn onboarding(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<Onboarding>,
) -> ApiResult<Json<Me>> {
    if user.role().is_some() {
        return Err(ApiError::Conflict("already_onboarded"));
    }
    let name = me::validate_display_name(&body.display_name)?;
    let loc = body.location.map(|l| l.validate("location")).transpose()?;
    let mut tx = state.db.begin().await?;
    me::validate_place(&mut *tx, body.wilaya_code, body.commune_id).await?;

    let updated = sqlx::query(
        "UPDATE users SET role = $2::user_role, display_name = $3, wilaya_code = $4, commune_id = $5,
             location = ST_SetSRID(ST_MakePoint($7, $6), 4326)::geography
         WHERE id = $1 AND role IS NULL",
    )
    .bind(user.id)
    .bind(body.role.as_str())
    .bind(&name)
    .bind(body.wilaya_code)
    .bind(body.commune_id)
    .bind(loc.map(|l| l.lat))
    .bind(loc.map(|l| l.lng))
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::Conflict("already_onboarded"));
    }

    match body.role {
        Role::Agent => {
            sqlx::query("INSERT INTO agent_profiles (user_id) VALUES ($1)")
                .bind(user.id)
                .execute(&mut *tx)
                .await?;
        }
        Role::Farmer => {
            // An Agent may already have registered this Farmer by phone: the
            // verified phone proves it is theirs, so claim that profile.
            let claimed = sqlx::query(
                "UPDATE farmer_profiles SET user_id = $1
                 WHERE id = (SELECT id FROM farmer_profiles
                             WHERE user_id IS NULL AND phone = (SELECT phone FROM users WHERE id = $1)
                             ORDER BY created_at LIMIT 1)",
            )
            .bind(user.id)
            .execute(&mut *tx)
            .await?;
            if claimed.rows_affected() == 0 {
                sqlx::query(
                    "INSERT INTO farmer_profiles (id, user_id, display_name, phone, wilaya_code, commune_id, location)
                     SELECT $1, id, display_name, phone, wilaya_code, commune_id, location FROM users WHERE id = $2",
                )
                .bind(Uuid::now_v7())
                .bind(user.id)
                .execute(&mut *tx)
                .await?;
            }
        }
        Role::Buyer => {}
    }
    let me = me::load(&mut *tx, user.id).await?;
    tx.commit().await?;
    Ok(Json(me))
}
