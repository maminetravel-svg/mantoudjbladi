//! Image upload. Files are processed into AVIF + WebP variants; only those
//! are stored and served.

use ::media::{MediaStore, ProcessError};
use axum::{
    Json,
    extract::{DefaultBodyLimit, Multipart, State},
    http::StatusCode,
};
use bytes::Bytes;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgExecutor;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::AuthUser,
};

pub const MAX_UPLOAD_BYTES: usize = 15 * 1024 * 1024;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(upload_image))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES + 64 * 1024))
        // Slow mobile networks need time to send a photo.
        .layer(tower_http::timeout::TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            std::time::Duration::from_secs(120),
        ))
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct VariantUrls {
    pub width: u32,
    pub height: u32,
    pub avif: String,
    pub webp: String,
}

/// An uploaded image. Use `blurhash` as a placeholder while variants load,
/// and `width`/`height` to reserve space.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MediaView {
    pub id: Uuid,
    pub width: i32,
    pub height: i32,
    pub blurhash: Option<String>,
    /// 320 px on the long edge.
    pub thumb: VariantUrls,
    /// 720 px.
    pub card: VariantUrls,
    /// 1600 px.
    pub full: VariantUrls,
}

/// Columns needed to build a `MediaView`; select them with a prefix via `media_cols`.
#[derive(Debug, sqlx::FromRow)]
pub struct MediaRow {
    pub id: Uuid,
    pub storage_key: String,
    pub width: i32,
    pub height: i32,
    pub blurhash: Option<String>,
    pub variants: Value,
}

impl MediaRow {
    pub fn view(&self, store: &dyn MediaStore) -> MediaView {
        let variant = |name: &str| {
            let v = &self.variants[name];
            VariantUrls {
                width: v["w"].as_u64().unwrap_or(0) as u32,
                height: v["h"].as_u64().unwrap_or(0) as u32,
                avif: store.public_url(&format!("{}/{name}.avif", self.storage_key)),
                webp: store.public_url(&format!("{}/{name}.webp", self.storage_key)),
            }
        };
        MediaView {
            id: self.id,
            width: self.width,
            height: self.height,
            blurhash: self.blurhash.clone(),
            thumb: variant("thumb"),
            card: variant("card"),
            full: variant("full"),
        }
    }
}

/// Media owned by `owner` among `ids`, in the order given. Errors if any is
/// missing or someone else's.
pub async fn owned(
    db: impl PgExecutor<'_>,
    owner: Uuid,
    ids: &[Uuid],
    field: &str,
) -> ApiResult<Vec<MediaRow>> {
    let mut rows: std::collections::HashMap<Uuid, MediaRow> = sqlx::query_as::<_, MediaRow>(
        "SELECT id, storage_key, width, height, blurhash, variants FROM media
         WHERE id = ANY($1) AND owner_user_id = $2",
    )
    .bind(ids)
    .bind(owner)
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|r| (r.id, r))
    .collect();
    ids.iter()
        .map(|id| {
            rows.remove(id)
                .ok_or_else(|| ApiError::field(field, "unknown_media"))
        })
        .collect()
}

/// Upload one image (`multipart/form-data`, field `file`): JPEG, PNG or WebP,
/// up to 15 MB and 40 megapixels. Returns its variant URLs; attach it to a
/// Listing with `media_ids`. Unattached uploads are deleted after a day.
#[utoipa::path(post, path = "/media/images", tag = "media", security(("bearer" = [])),
    request_body(content_type = "multipart/form-data", description = "Field `file`: the image"),
    responses(
        (status = 201, description = "Stored", body = MediaView),
        (status = 413, description = "`file_too_large` or `image_too_large`", body = crate::error::Problem),
        (status = 415, description = "`unsupported_format` (convert HEIC to JPEG on the device)", body = crate::error::Problem),
        (status = 422, description = "`file` field missing or unreadable", body = crate::error::Problem),
    ))]
async fn upload_image(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> ApiResult<(StatusCode, Json<MediaView>)> {
    if user.actor.blocked || user.role().is_none() && !user.actor.is_admin() {
        return Err(ApiError::Forbidden);
    }
    // The body limit can trip while reading either the field headers or its data.
    let read_error = |e: axum::extract::multipart::MultipartError| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            ApiError::Status(StatusCode::PAYLOAD_TOO_LARGE, "file_too_large")
        } else {
            ApiError::InvalidBody(e.body_text())
        }
    };
    let mut file: Option<Bytes> = None;
    while let Some(field) = multipart.next_field().await.map_err(read_error)? {
        if field.name() == Some("file") {
            let data = field.bytes().await.map_err(read_error)?;
            file = Some(data);
            break;
        }
    }
    let data = file.ok_or_else(|| ApiError::field("file", "required"))?;
    if data.len() > MAX_UPLOAD_BYTES {
        return Err(ApiError::Status(
            StatusCode::PAYLOAD_TOO_LARGE,
            "file_too_large",
        ));
    }

    let processed = {
        let _slot = state
            .image_slots
            .acquire()
            .await
            .map_err(|e| anyhow::anyhow!(e))?;
        tokio::task::spawn_blocking(move || ::media::process(&data))
            .await
            .map_err(|e| anyhow::anyhow!(e))?
            .map_err(|e| match e {
                ProcessError::UnsupportedFormat => {
                    ApiError::Status(StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported_format")
                }
                ProcessError::TooLarge => {
                    ApiError::Status(StatusCode::PAYLOAD_TOO_LARGE, "image_too_large")
                }
                ProcessError::Decode(_) => ApiError::field("file", "unreadable_image"),
                ProcessError::Encode(e) => ApiError::Internal(anyhow::anyhow!("encode: {e}")),
            })?
    };

    let prefix = processed.key_prefix();
    for v in &processed.variants {
        state
            .media
            .put(
                &format!("{prefix}/{}.avif", v.name),
                Bytes::from(v.avif.clone()),
                "image/avif",
            )
            .await
            .map_err(|e| anyhow::anyhow!(e))?;
        state
            .media
            .put(
                &format!("{prefix}/{}.webp", v.name),
                Bytes::from(v.webp.clone()),
                "image/webp",
            )
            .await
            .map_err(|e| anyhow::anyhow!(e))?;
    }
    let variants: serde_json::Map<String, Value> = processed
        .variants
        .iter()
        .map(|v| (v.name.to_owned(), json!({ "w": v.width, "h": v.height })))
        .collect();
    let row = MediaRow {
        id: Uuid::now_v7(),
        storage_key: prefix,
        width: processed.width as i32,
        height: processed.height as i32,
        blurhash: Some(processed.blurhash.clone()),
        variants: Value::Object(variants),
    };
    sqlx::query(
        "INSERT INTO media (id, owner_user_id, storage_key, width, height, blurhash, bytes, variants)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(row.id)
    .bind(user.id)
    .bind(&row.storage_key)
    .bind(row.width)
    .bind(row.height)
    .bind(&row.blurhash)
    .bind(processed.total_bytes() as i32)
    .bind(&row.variants)
    .execute(&state.db)
    .await?;
    Ok((StatusCode::CREATED, Json(row.view(&*state.media))))
}

/// Deletes media nobody references that is older than a day. Files shared
/// by identical uploads are kept while any row still points at them.
pub async fn collect_garbage(state: &AppState) -> anyhow::Result<u64> {
    let orphans: Vec<(Uuid, String)> = sqlx::query_as(
        "DELETE FROM media m
         WHERE m.created_at < now() - interval '1 day'
           AND NOT EXISTS (SELECT 1 FROM listing_media lm WHERE lm.media_id = m.id)
           AND NOT EXISTS (SELECT 1 FROM listings l WHERE l.cover_media_id = m.id)
           AND NOT EXISTS (SELECT 1 FROM users u WHERE u.avatar_media_id = m.id)
           AND NOT EXISTS (SELECT 1 FROM crop_types c WHERE c.icon_media_id = m.id)
           AND NOT EXISTS (SELECT 1 FROM equipment_types e WHERE e.icon_media_id = m.id)
         RETURNING m.id, m.storage_key",
    )
    .fetch_all(&state.db)
    .await?;
    let mut removed = 0;
    for (_, key) in &orphans {
        let still_used: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM media WHERE storage_key = $1)")
                .bind(key)
                .fetch_one(&state.db)
                .await?;
        if !still_used {
            state.media.delete_prefix(key).await?;
            removed += 1;
        }
    }
    Ok(removed)
}
