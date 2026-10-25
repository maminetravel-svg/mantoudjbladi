//! Listings: Crops, Land and Equipment, each an Offer or Wanted.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use domain::{Role, policy::Action, youtube};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Postgres, QueryBuilder, Transaction};
use time::{Date, OffsetDateTime};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use ::media::MediaStore;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser, Page, Pagination},
    facts,
    routes::{
        me::{LatLng, validate_place},
        media::{self, MediaRow, MediaView},
    },
};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_listing, search_listings))
        .routes(routes!(my_listings))
        .routes(routes!(map_listings))
        .routes(routes!(get_listing, update_listing, archive_listing))
}

// ---------------------------------------------------------------- Types

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Crop,
    Land,
    Equipment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Intent {
    /// The poster has something to sell or rent out.
    Offer,
    /// The poster wants to buy or rent something.
    Wanted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum DealType {
    Sale,
    Rent,
    /// Land only.
    Partnership,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum CropStage {
    Seeds,
    Growth,
    Flowering,
    Ready,
    Harvested,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PriceUnit {
    PerKg,
    Total,
    PerMonth,
    PerDay,
    PerHectare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    New,
    UsedGood,
    UsedFair,
    NeedsRepair,
}

/// `as_str`/`parse` matching the serde names, for binding to Postgres enums.
macro_rules! text_enum {
    ($t:ident { $($v:ident => $s:literal),* $(,)? }) => {
        impl $t {
            fn as_str(self) -> &'static str {
                match self { $(Self::$v => $s),* }
            }
            #[allow(dead_code)]
            fn parse(s: &str) -> Option<Self> {
                match s { $($s => Some(Self::$v),)* _ => None }
            }
        }
    };
}
text_enum!(Kind { Crop => "crop", Land => "land", Equipment => "equipment" });
text_enum!(Intent { Offer => "offer", Wanted => "wanted" });
text_enum!(DealType { Sale => "sale", Rent => "rent", Partnership => "partnership" });
text_enum!(CropStage { Seeds => "seeds", Growth => "growth", Flowering => "flowering", Ready => "ready", Harvested => "harvested" });
text_enum!(PriceUnit { PerKg => "per_kg", Total => "total", PerMonth => "per_month", PerDay => "per_day", PerHectare => "per_hectare" });
text_enum!(Condition { New => "new", UsedGood => "used_good", UsedFair => "used_fair", NeedsRepair => "needs_repair" });

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CropDetails {
    pub crop_type_id: i32,
    pub stage: Option<CropStage>,
    #[schema(value_type = Option<String>, format = Date)]
    pub planting_date: Option<Date>,
    #[schema(value_type = Option<String>, format = Date)]
    pub expected_harvest: Option<Date>,
    pub estimated_quantity_kg: Option<i32>,
    pub market_target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LandDetails {
    pub area_m2: Option<i32>,
    pub deal_type: DealType,
    #[serde(default)]
    pub water_source: Vec<String>,
    pub soil: Option<String>,
    #[serde(default)]
    pub has_documents: bool,
    #[serde(default)]
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EquipmentDetails {
    pub equipment_type_id: i32,
    /// `sale` or `rent`.
    pub deal_type: DealType,
    pub condition: Option<Condition>,
    pub year: Option<i16>,
}

/// Per-kind fields, tagged by `kind`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Details {
    Crop(CropDetails),
    Land(LandDetails),
    Equipment(EquipmentDetails),
}

impl Details {
    fn kind(&self) -> Kind {
        match self {
            Details::Crop(_) => Kind::Crop,
            Details::Land(_) => Kind::Land,
            Details::Equipment(_) => Kind::Equipment,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub struct Price {
    /// Integer DZD centimes (100 = 1 DZD).
    pub dzd_centimes: i64,
    pub unit: PriceUnit,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListingSummary {
    pub id: Uuid,
    pub kind: Kind,
    pub intent: Intent,
    pub title: String,
    pub wilaya_code: i16,
    pub commune_id: Option<i32>,
    pub price: Option<Price>,
    pub negotiable: bool,
    /// `pending`, `approved`, `rejected` or `archived`.
    pub status: String,
    pub crop_type_id: Option<i32>,
    pub stage: Option<CropStage>,
    pub deal_type: Option<DealType>,
    /// Present when searching near a position.
    pub distance_km: Option<f64>,
    /// First photo, if any.
    pub cover: Option<MediaView>,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PersonCard {
    pub id: Uuid,
    pub display_name: Option<String>,
    pub rating_avg: Option<f64>,
    pub rating_count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Listing {
    #[serde(flatten)]
    pub summary: ListingSummary,
    pub description: String,
    pub location: Option<LatLng>,
    pub youtube_video_ids: Vec<String>,
    /// Photos in display order; the first is the cover.
    pub media: Vec<MediaView>,
    pub details: Details,
    pub rejection_reason: Option<String>,
    /// Who posted it. Phone numbers are shared only once a request is accepted.
    pub owner: PersonCard,
    /// The Farmer, for Crop Offers.
    pub farmer: Option<PersonCard>,
    /// Whether the signed-in user may edit it and answer its requests.
    pub can_manage: bool,
}

// ---------------------------------------------------------------- Rows

#[derive(sqlx::FromRow)]
struct SummaryRow {
    id: Uuid,
    kind: String,
    intent: String,
    title: String,
    wilaya_code: i16,
    commune_id: Option<i32>,
    price_dzd_centimes: Option<i64>,
    price_unit: Option<String>,
    negotiable: bool,
    status: String,
    crop_type_id: Option<i32>,
    stage: Option<String>,
    deal_type: Option<String>,
    distance_km: Option<f64>,
    created_at: OffsetDateTime,
    cover_id: Option<Uuid>,
    cover_key: Option<String>,
    cover_w: Option<i32>,
    cover_h: Option<i32>,
    cover_blurhash: Option<String>,
    cover_variants: Option<Value>,
}

impl SummaryRow {
    fn into_summary(self, store: &dyn MediaStore) -> ListingSummary {
        let r = self;
        let cover = match (r.cover_id, r.cover_key, r.cover_variants) {
            (Some(id), Some(storage_key), Some(variants)) => Some(
                MediaRow {
                    id,
                    storage_key,
                    width: r.cover_w.unwrap_or(0),
                    height: r.cover_h.unwrap_or(0),
                    blurhash: r.cover_blurhash,
                    variants,
                }
                .view(store),
            ),
            _ => None,
        };
        ListingSummary {
            cover,
            id: r.id,
            kind: Kind::parse(&r.kind).expect("valid kind"),
            intent: Intent::parse(&r.intent).expect("valid intent"),
            title: r.title,
            wilaya_code: r.wilaya_code,
            commune_id: r.commune_id,
            price: r
                .price_dzd_centimes
                .zip(r.price_unit.as_deref().and_then(PriceUnit::parse))
                .map(|(dzd_centimes, unit)| Price { dzd_centimes, unit }),
            negotiable: r.negotiable,
            status: r.status,
            crop_type_id: r.crop_type_id,
            stage: r.stage.as_deref().and_then(CropStage::parse),
            deal_type: r.deal_type.as_deref().and_then(DealType::parse),
            distance_km: r.distance_km,
            created_at: r.created_at,
        }
    }
}

/// Selects summary columns; `$near` is the geography to measure from, or NULL.
fn summary_select(near: &str) -> String {
    format!(
        "SELECT l.id, l.kind::text AS kind, l.intent::text AS intent, l.title, l.wilaya_code, l.commune_id,
                l.price_dzd_centimes, l.price_unit, l.negotiable, l.status::text AS status,
                c.crop_type_id, c.stage::text AS stage,
                COALESCE(ld.deal_type, ed.deal_type)::text AS deal_type,
                ST_Distance(l.location, {near}) / 1000 AS distance_km,
                l.created_at, cm.id AS cover_id, cm.storage_key AS cover_key, cm.width AS cover_w,
                cm.height AS cover_h, cm.blurhash AS cover_blurhash, cm.variants AS cover_variants
         FROM listings l
         LEFT JOIN crop_details c ON c.listing_id = l.id
         LEFT JOIN land_details ld ON ld.listing_id = l.id
         LEFT JOIN equipment_details ed ON ed.listing_id = l.id
         LEFT JOIN media cm ON cm.id = l.cover_media_id"
    )
}

// ---------------------------------------------------------------- Validation

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewListing {
    pub intent: Intent,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub wilaya_code: i16,
    pub commune_id: Option<i32>,
    pub location: Option<LatLng>,
    pub price: Option<Price>,
    #[serde(default = "yes")]
    pub negotiable: bool,
    /// Links to videos on the channel; up to 5.
    #[serde(default)]
    pub youtube_urls: Vec<String>,
    /// Uploaded images (`POST /media/images`) in display order; up to 10.
    #[serde(default)]
    pub media_ids: Vec<Uuid>,
    /// For Crop Offers: the Farmer the crop belongs to. Defaults to the
    /// signed-in Farmer's own profile.
    pub farmer_id: Option<Uuid>,
    pub details: Details,
    /// Client-generated UUID; retrying with the same value returns the same Listing.
    pub client_ref: Option<Uuid>,
}

fn yes() -> bool {
    true
}

fn validate_title(t: &str) -> ApiResult<String> {
    let t = t.trim();
    if !(3..=120).contains(&t.chars().count()) {
        return Err(ApiError::field("title", "length"));
    }
    Ok(t.to_owned())
}

fn validate_description(d: &str) -> ApiResult<String> {
    let d = d.trim();
    if d.chars().count() > 5000 {
        return Err(ApiError::field("description", "too_long"));
    }
    Ok(d.to_owned())
}

fn validate_videos(urls: &[String]) -> ApiResult<Vec<String>> {
    if urls.len() > 5 {
        return Err(ApiError::field("youtube_urls", "too_many"));
    }
    let mut ids = Vec::with_capacity(urls.len());
    for (i, u) in urls.iter().enumerate() {
        let id = youtube::video_id(u)
            .ok_or_else(|| ApiError::field(format!("youtube_urls[{i}]"), "invalid_youtube_url"))?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

fn validate_price(p: Option<Price>) -> ApiResult<Option<Price>> {
    match p {
        Some(p) if p.dzd_centimes < 0 => Err(ApiError::field("price.dzd_centimes", "negative")),
        p => Ok(p),
    }
}

async fn validate_details(tx: &mut Transaction<'_, Postgres>, d: &Details) -> ApiResult<()> {
    match d {
        Details::Crop(c) => {
            let ok: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM crop_types WHERE id = $1 AND active)",
            )
            .bind(c.crop_type_id)
            .fetch_one(&mut **tx)
            .await?;
            if !ok {
                return Err(ApiError::field("details.crop_type_id", "unknown"));
            }
            if c.estimated_quantity_kg.is_some_and(|q| q <= 0) {
                return Err(ApiError::field(
                    "details.estimated_quantity_kg",
                    "must_be_positive",
                ));
            }
            if let (Some(p), Some(h)) = (c.planting_date, c.expected_harvest)
                && h < p
            {
                return Err(ApiError::field(
                    "details.expected_harvest",
                    "before_planting",
                ));
            }
        }
        Details::Land(l) => {
            if l.area_m2.is_some_and(|a| a <= 0) {
                return Err(ApiError::field("details.area_m2", "must_be_positive"));
            }
        }
        Details::Equipment(e) => {
            if e.deal_type == DealType::Partnership {
                return Err(ApiError::field("details.deal_type", "not_allowed"));
            }
            let ok: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM equipment_types WHERE id = $1 AND active)",
            )
            .bind(e.equipment_type_id)
            .fetch_one(&mut **tx)
            .await?;
            if !ok {
                return Err(ApiError::field("details.equipment_type_id", "unknown"));
            }
            if e.year.is_some_and(|y| !(1950..=2100).contains(&y)) {
                return Err(ApiError::field("details.year", "out_of_range"));
            }
        }
    }
    Ok(())
}

async fn write_details(tx: &mut Transaction<'_, Postgres>, id: Uuid, d: &Details) -> ApiResult<()> {
    for table in ["crop_details", "land_details", "equipment_details"] {
        sqlx::query(&format!("DELETE FROM {table} WHERE listing_id = $1"))
            .bind(id)
            .execute(&mut **tx)
            .await?;
    }
    match d {
        Details::Crop(c) => {
            sqlx::query(
                "INSERT INTO crop_details (listing_id, crop_type_id, stage, planting_date, expected_harvest,
                                           estimated_quantity_kg, market_target)
                 VALUES ($1, $2, $3::crop_stage, $4, $5, $6, $7)",
            )
            .bind(id)
            .bind(c.crop_type_id)
            .bind(c.stage.map(CropStage::as_str))
            .bind(c.planting_date)
            .bind(c.expected_harvest)
            .bind(c.estimated_quantity_kg)
            .bind(&c.market_target)
            .execute(&mut **tx)
            .await?;
        }
        Details::Land(l) => {
            sqlx::query(
                "INSERT INTO land_details (listing_id, area_m2, deal_type, water_source, soil, has_documents, features)
                 VALUES ($1, $2, $3::deal_type, $4, $5, $6, $7)",
            )
            .bind(id)
            .bind(l.area_m2)
            .bind(l.deal_type.as_str())
            .bind(&l.water_source)
            .bind(&l.soil)
            .bind(l.has_documents)
            .bind(&l.features)
            .execute(&mut **tx)
            .await?;
        }
        Details::Equipment(e) => {
            sqlx::query(
                "INSERT INTO equipment_details (listing_id, equipment_type_id, deal_type, condition, year)
                 VALUES ($1, $2, $3::deal_type, $4, $5)",
            )
            .bind(id)
            .bind(e.equipment_type_id)
            .bind(e.deal_type.as_str())
            .bind(e.condition.map(Condition::as_str))
            .bind(e.year)
            .execute(&mut **tx)
            .await?;
        }
    }
    Ok(())
}

fn check_media_ids(ids: &[Uuid]) -> ApiResult<()> {
    if ids.len() > 10 {
        return Err(ApiError::field("media_ids", "too_many"));
    }
    let mut seen = std::collections::HashSet::new();
    if !ids.iter().all(|id| seen.insert(id)) {
        return Err(ApiError::field("media_ids", "duplicate"));
    }
    Ok(())
}

/// Replaces the Listing's photos; the first becomes the cover.
async fn write_media(tx: &mut Transaction<'_, Postgres>, id: Uuid, ids: &[Uuid]) -> ApiResult<()> {
    sqlx::query("DELETE FROM listing_media WHERE listing_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO listing_media (listing_id, media_id, position)
         SELECT $1, m, (o - 1)::smallint FROM unnest($2::uuid[]) WITH ORDINALITY AS t(m, o)",
    )
    .bind(id)
    .bind(ids)
    .execute(&mut **tx)
    .await?;
    sqlx::query("UPDATE listings SET cover_media_id = $2 WHERE id = $1")
        .bind(id)
        .bind(ids.first())
        .execute(&mut **tx)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------- Loading

async fn load(state: &AppState, user: &AuthUser, id: Uuid) -> ApiResult<(Listing, OffsetDateTime)> {
    let row: SummaryRow = sqlx::query_as(&format!("{} WHERE l.id = $1", summary_select("NULL")))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;
    let facts = facts::listing(&state.db, id).await;
    let can_manage = facts
        .as_ref()
        .is_ok_and(|f| domain::policy::can(&user.actor, &Action::EditListing(f)));
    // Unapproved Listings are only visible to those who manage them and admins.
    if row.status != "approved" && !can_manage && !user.actor.is_admin() {
        return Err(ApiError::NotFound);
    }

    #[derive(sqlx::FromRow)]
    struct Extra {
        description: String,
        lat: Option<f64>,
        lng: Option<f64>,
        youtube_video_ids: Vec<String>,
        rejection_reason: Option<String>,
        owner_user_id: Uuid,
        owner_name: Option<String>,
        farmer_id: Option<Uuid>,
        farmer_name: Option<String>,
        updated_at: OffsetDateTime,
        details: Value,
    }
    let x: Extra = sqlx::query_as(
        "SELECT l.description, ST_Y(l.location::geometry) AS lat, ST_X(l.location::geometry) AS lng,
                l.youtube_video_ids, l.rejection_reason, l.owner_user_id, u.display_name AS owner_name,
                l.farmer_id, f.display_name AS farmer_name, l.updated_at,
                COALESCE(
                    (SELECT to_jsonb(c) - 'listing_id' || jsonb_build_object('kind', 'crop') FROM crop_details c WHERE c.listing_id = l.id),
                    (SELECT to_jsonb(d) - 'listing_id' || jsonb_build_object('kind', 'land') FROM land_details d WHERE d.listing_id = l.id),
                    (SELECT to_jsonb(e) - 'listing_id' || jsonb_build_object('kind', 'equipment') FROM equipment_details e WHERE e.listing_id = l.id)
                ) AS details
         FROM listings l JOIN users u ON u.id = l.owner_user_id
         LEFT JOIN farmer_profiles f ON f.id = l.farmer_id
         WHERE l.id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    let (owner_avg, owner_count): (Option<f64>, i64) = sqlx::query_as(
        "SELECT avg(rating)::float8, count(*) FROM reviews WHERE subject_user_id = $1",
    )
    .bind(x.owner_user_id)
    .fetch_one(&state.db)
    .await?;
    let farmer = match x.farmer_id {
        Some(fid) => {
            let (avg, count): (Option<f64>, i64) = sqlx::query_as(
                "SELECT avg(rating)::float8, count(*) FROM reviews WHERE subject_farmer_id = $1",
            )
            .bind(fid)
            .fetch_one(&state.db)
            .await?;
            Some(PersonCard {
                id: fid,
                display_name: x.farmer_name,
                rating_avg: avg,
                rating_count: count,
            })
        }
        None => None,
    };
    let media: Vec<MediaView> = sqlx::query_as::<_, MediaRow>(
        "SELECT m.id, m.storage_key, m.width, m.height, m.blurhash, m.variants
         FROM listing_media lm JOIN media m ON m.id = lm.media_id
         WHERE lm.listing_id = $1 ORDER BY lm.position",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?
    .iter()
    .map(|m| m.view(&*state.media))
    .collect();
    let details: Details = serde_json::from_value(x.details)
        .map_err(|e| anyhow::anyhow!("listing {id} details: {e}"))?;
    Ok((
        Listing {
            summary: row.into_summary(&*state.media),
            description: x.description,
            location: x.lat.zip(x.lng).map(|(lat, lng)| LatLng { lat, lng }),
            youtube_video_ids: x.youtube_video_ids,
            media,
            details,
            rejection_reason: x.rejection_reason,
            owner: PersonCard {
                id: x.owner_user_id,
                display_name: x.owner_name,
                rating_avg: owner_avg,
                rating_count: owner_count,
            },
            farmer,
            can_manage,
        },
        x.updated_at,
    ))
}

fn etag(updated_at: OffsetDateTime) -> String {
    format!("\"{}\"", updated_at.unix_timestamp_nanos() / 1000)
}

fn with_etag(status: StatusCode, listing: Listing, updated_at: OffsetDateTime) -> Response {
    (status, [(header::ETAG, etag(updated_at))], Json(listing)).into_response()
}

// ---------------------------------------------------------------- Handlers

/// Post a Listing. It is `pending` until an Admin approves it.
#[utoipa::path(post, path = "/listings", tag = "listings", security(("bearer" = [])), request_body = NewListing,
    responses(
        (status = 201, description = "Created (pending approval)", body = Listing),
        (status = 200, description = "Already created with this client_ref", body = Listing),
        (status = 403, description = "Not allowed to post for this Farmer", body = crate::error::Problem),
        (status = 422, description = "Invalid input", body = crate::error::Problem),
    ))]
async fn create_listing(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<NewListing>,
) -> ApiResult<Response> {
    if let Some(r) = body.client_ref {
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM listings WHERE client_ref = $1 AND owner_user_id = $2",
        )
        .bind(r)
        .bind(user.id)
        .fetch_optional(&state.db)
        .await?;
        if let Some(id) = existing {
            let (l, at) = load(&state, &user, id).await?;
            return Ok(with_etag(StatusCode::OK, l, at));
        }
    }
    let kind = body.details.kind();
    let crop_offer = kind == Kind::Crop && body.intent == Intent::Offer;
    let farmer_id = match (crop_offer, body.farmer_id) {
        (true, Some(f)) => Some(f),
        (true, None) => Some(
            facts::own_farmer_id(&state.db, user.id)
                .await?
                .ok_or_else(|| ApiError::field("farmer_id", "required"))?,
        ),
        (false, Some(_)) => return Err(ApiError::field("farmer_id", "only_for_crop_offers")),
        (false, None) => None,
    };
    let farmer_facts = match farmer_id {
        Some(f) => Some(
            facts::farmer(&state.db, f)
                .await
                .map_err(|_| ApiError::field("farmer_id", "unknown"))?,
        ),
        None => None,
    };
    facts::require(
        &user,
        &Action::CreateListing {
            for_farmer: farmer_facts.as_ref(),
        },
    )?;

    let title = validate_title(&body.title)?;
    let description = validate_description(&body.description)?;
    let videos = validate_videos(&body.youtube_urls)?;
    check_media_ids(&body.media_ids)?;
    let price = validate_price(body.price)?;
    let loc = body.location.map(|l| l.validate("location")).transpose()?;

    let mut tx = state.db.begin().await?;
    validate_place(&mut *tx, body.wilaya_code, body.commune_id).await?;
    validate_details(&mut tx, &body.details).await?;
    let id = Uuid::now_v7();
    let posted_by_agent =
        (farmer_id.is_some() && user.role() == Some(Role::Agent)).then_some(user.id);
    sqlx::query(
        "INSERT INTO listings (id, kind, intent, owner_user_id, farmer_id, posted_by_agent_id, title, description,
                               wilaya_code, commune_id, location, price_dzd_centimes, price_unit, negotiable,
                               youtube_video_ids, client_ref)
         VALUES ($1, $2::listing_kind, $3::listing_intent, $4, $5, $6, $7, $8, $9, $10,
                 ST_SetSRID(ST_MakePoint($12, $11), 4326)::geography, $13, $14, $15, $16, $17)",
    )
    .bind(id)
    .bind(kind.as_str())
    .bind(body.intent.as_str())
    .bind(user.id)
    .bind(farmer_id)
    .bind(posted_by_agent)
    .bind(&title)
    .bind(&description)
    .bind(body.wilaya_code)
    .bind(body.commune_id)
    .bind(loc.map(|l| l.lat))
    .bind(loc.map(|l| l.lng))
    .bind(price.map(|p| p.dzd_centimes))
    .bind(price.map(|p| p.unit.as_str()))
    .bind(body.negotiable)
    .bind(&videos)
    .bind(body.client_ref)
    .execute(&mut *tx)
    .await?;
    write_details(&mut tx, id, &body.details).await?;
    media::owned(&mut *tx, user.id, &body.media_ids, "media_ids").await?;
    write_media(&mut tx, id, &body.media_ids).await?;
    tx.commit().await?;
    let (l, at) = load(&state, &user, id).await?;
    Ok(with_etag(StatusCode::CREATED, l, at))
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    Recent,
    Nearest,
    PriceAsc,
    PriceDesc,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchQuery {
    pub kind: Option<Kind>,
    pub intent: Option<Intent>,
    pub wilaya_code: Option<i16>,
    pub commune_id: Option<i32>,
    pub crop_type_id: Option<i32>,
    pub equipment_type_id: Option<i32>,
    pub deal_type: Option<DealType>,
    pub stage: Option<CropStage>,
    /// In DZD centimes.
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    /// With `lat`/`lng`: only within this radius (1..=500 km).
    pub radius_km: Option<f64>,
    /// Free text, Arabic or French; accents and small typos are tolerated.
    pub q: Option<String>,
    /// `recent` (default, paginated with `cursor`), `nearest` (needs lat/lng), `price_asc`, `price_desc`.
    #[param(inline)]
    pub sort: Option<Sort>,
}

/// Search approved Listings.
#[utoipa::path(get, path = "/listings", tag = "listings", security(()),
    params(SearchQuery, Pagination),
    responses((status = 200, description = "Matching listings", body = Page<ListingSummary>),
              (status = 422, description = "Invalid filters", body = crate::error::Problem)))]
async fn search_listings(
    State(state): State<AppState>,
    Query(q): Query<SearchQuery>,
    page: Pagination,
) -> ApiResult<impl IntoResponse> {
    let near = match (q.lat, q.lng) {
        (Some(lat), Some(lng)) => Some(LatLng { lat, lng }.validate("lat")?),
        (None, None) => None,
        _ => return Err(ApiError::field("lng", "required")),
    };
    let sort = q.sort.unwrap_or_default();
    if sort == Sort::Nearest && near.is_none() {
        return Err(ApiError::field("lat", "required"));
    }
    if q.radius_km.is_some() && near.is_none() {
        return Err(ApiError::field("lat", "required"));
    }
    if q.radius_km.is_some_and(|r| !(1.0..=500.0).contains(&r)) {
        return Err(ApiError::field("radius_km", "out_of_range"));
    }
    let limit = page.limit();
    let cursor = page.cursor_id()?;

    let mut b: QueryBuilder<Postgres> = QueryBuilder::new("WITH here AS (SELECT ");
    match near {
        Some(p) => {
            b.push("ST_SetSRID(ST_MakePoint(")
                .push_bind(p.lng)
                .push(", ")
                .push_bind(p.lat);
            b.push("), 4326)::geography AS p) ");
        }
        None => {
            b.push("NULL::geography AS p) ");
        }
    }
    b.push(summary_select("(SELECT p FROM here)"));
    b.push(" WHERE l.status = 'approved'");
    if let Some(k) = q.kind {
        b.push(" AND l.kind = ")
            .push_bind(k.as_str())
            .push("::listing_kind");
    }
    if let Some(i) = q.intent {
        b.push(" AND l.intent = ")
            .push_bind(i.as_str())
            .push("::listing_intent");
    }
    if let Some(w) = q.wilaya_code {
        b.push(" AND l.wilaya_code = ").push_bind(w);
    }
    if let Some(c) = q.commune_id {
        b.push(" AND l.commune_id = ").push_bind(c);
    }
    if let Some(c) = q.crop_type_id {
        b.push(" AND c.crop_type_id = ").push_bind(c);
    }
    if let Some(e) = q.equipment_type_id {
        b.push(" AND ed.equipment_type_id = ").push_bind(e);
    }
    if let Some(s) = q.stage {
        b.push(" AND c.stage = ")
            .push_bind(s.as_str())
            .push("::crop_stage");
    }
    if let Some(d) = q.deal_type {
        b.push(" AND COALESCE(ld.deal_type, ed.deal_type) = ")
            .push_bind(d.as_str())
            .push("::deal_type");
    }
    if let Some(p) = q.min_price {
        b.push(" AND l.price_dzd_centimes >= ").push_bind(p);
    }
    if let Some(p) = q.max_price {
        b.push(" AND l.price_dzd_centimes <= ").push_bind(p);
    }
    if let Some(r) = q.radius_km {
        b.push(" AND ST_DWithin(l.location, (SELECT p FROM here), ")
            .push_bind(r * 1000.0)
            .push(")");
    }
    if let Some(text) = q.q.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        if text.chars().count() > 100 {
            return Err(ApiError::field("q", "too_long"));
        }
        b.push(" AND (l.search @@ websearch_to_tsquery('simple', immutable_unaccent(")
            .push_bind(text.to_owned());
        b.push(")) OR l.title % ")
            .push_bind(text.to_owned())
            .push(")");
    }
    if sort == Sort::Recent
        && let Some(c) = cursor
    {
        b.push(" AND l.id < ").push_bind(c);
    }
    b.push(match sort {
        Sort::Recent => " ORDER BY l.id DESC",
        Sort::Nearest => " ORDER BY distance_km NULLS LAST, l.id DESC",
        Sort::PriceAsc => " ORDER BY l.price_dzd_centimes ASC NULLS LAST, l.id DESC",
        Sort::PriceDesc => " ORDER BY l.price_dzd_centimes DESC NULLS LAST, l.id DESC",
    });
    b.push(" LIMIT ").push_bind(limit + 1);

    let rows: Vec<SummaryRow> = b.build_query_as().fetch_all(&state.db).await?;
    let items: Vec<ListingSummary> = rows
        .into_iter()
        .map(|r| r.into_summary(&*state.media))
        .collect();
    let mut page = Page::from_rows(items, limit, |l| l.id);
    if sort != Sort::Recent {
        page.next_cursor = None; // only the recent feed is paginated
    }
    Ok((
        [(
            header::CACHE_CONTROL,
            "public, max-age=30, stale-while-revalidate=120",
        )],
        Json(page),
    ))
}

/// Listings the signed-in user posted or manages (any status), newest first.
#[utoipa::path(get, path = "/listings/mine", tag = "listings", security(("bearer" = [])),
    params(Pagination),
    responses((status = 200, description = "My listings", body = Page<ListingSummary>)))]
async fn my_listings(
    State(state): State<AppState>,
    user: AuthUser,
    page: Pagination,
) -> ApiResult<Json<Page<ListingSummary>>> {
    let limit = page.limit();
    let rows: Vec<SummaryRow> = sqlx::query_as(&format!(
        "{} LEFT JOIN farmer_profiles f ON f.id = l.farmer_id
         LEFT JOIN mandates m ON m.farmer_id = l.farmer_id AND m.status = 'active'
         WHERE l.status <> 'archived'
           AND CASE WHEN l.farmer_id IS NULL THEN l.owner_user_id = $1
                    ELSE f.user_id = $1 OR m.agent_id = $1
                         OR (f.user_id IS NULL AND f.created_by_agent_id = $1 AND m.agent_id IS NULL) END
           AND ($2::uuid IS NULL OR l.id < $2)
         ORDER BY l.id DESC LIMIT $3",
        summary_select("NULL")
    ))
    .bind(user.id)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .fetch_all(&state.db)
    .await?;
    let items = rows
        .into_iter()
        .map(|r| r.into_summary(&*state.media))
        .collect();
    Ok(Json(Page::from_rows(items, limit, |l: &ListingSummary| {
        l.id
    })))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct MapQuery {
    /// `min_lng,min_lat,max_lng,max_lat`
    pub bbox: String,
    pub kind: Option<Kind>,
    pub intent: Option<Intent>,
}

/// Approved Listings with a position inside a bounding box, as GeoJSON points
/// for map clustering (at most 2000).
#[utoipa::path(get, path = "/listings/map", tag = "listings", security(()),
    params(MapQuery),
    responses((status = 200, description = "GeoJSON FeatureCollection", body = Object),
              (status = 422, description = "Invalid bbox", body = crate::error::Problem)))]
async fn map_listings(
    State(state): State<AppState>,
    Query(q): Query<MapQuery>,
) -> ApiResult<impl IntoResponse> {
    let n: Vec<f64> = q
        .bbox
        .split(',')
        .map(|s| s.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| ApiError::field("bbox", "invalid"))?;
    let [min_lng, min_lat, max_lng, max_lat] = n[..] else {
        return Err(ApiError::field("bbox", "invalid"));
    };
    if min_lng >= max_lng || min_lat >= max_lat {
        return Err(ApiError::field("bbox", "invalid"));
    }
    let fc: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object('type', 'FeatureCollection', 'features', COALESCE(jsonb_agg(f), '[]'))
         FROM (
            SELECT jsonb_build_object(
                'type', 'Feature',
                'geometry', ST_AsGeoJSON(l.location::geometry, 6)::jsonb,
                'properties', jsonb_build_object('id', l.id, 'kind', l.kind, 'intent', l.intent,
                                                 'title', l.title, 'price_dzd_centimes', l.price_dzd_centimes,
                                                 'price_unit', l.price_unit)) AS f
            FROM listings l
            WHERE l.status = 'approved' AND l.location IS NOT NULL
              AND l.location && ST_MakeEnvelope($1, $2, $3, $4, 4326)::geography
              AND ($5::listing_kind IS NULL OR l.kind = $5::listing_kind)
              AND ($6::listing_intent IS NULL OR l.intent = $6::listing_intent)
            ORDER BY l.id DESC LIMIT 2000
         ) x",
    )
    .bind(min_lng)
    .bind(min_lat)
    .bind(max_lng)
    .bind(max_lat)
    .bind(q.kind.map(Kind::as_str))
    .bind(q.intent.map(Intent::as_str))
    .fetch_one(&state.db)
    .await?;
    Ok(([(header::CACHE_CONTROL, "public, max-age=60")], Json(fc)))
}

/// One Listing. Unapproved ones are visible only to their managers and Admins.
#[utoipa::path(get, path = "/listings/{id}", tag = "listings", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "Listing, with an ETag for If-Match", body = Listing),
              (status = 404, description = "Not found", body = crate::error::Problem)))]
async fn get_listing(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Response> {
    let (l, at) = load(&state, &user, id).await?;
    Ok(with_etag(StatusCode::OK, l, at))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateListing {
    pub title: Option<String>,
    pub description: Option<String>,
    pub wilaya_code: Option<i16>,
    pub commune_id: Option<i32>,
    pub location: Option<LatLng>,
    /// Send `null` to remove the price.
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<Price>)]
    pub price: Option<Option<Price>>,
    pub negotiable: Option<bool>,
    pub youtube_urls: Option<Vec<String>>,
    /// Replaces the photos, in display order.
    pub media_ids: Option<Vec<Uuid>>,
    /// Replaces all per-kind fields; `kind` must match the Listing.
    pub details: Option<Details>,
}

fn double_option<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

/// Edit a Listing. Changing what buyers see (title, description, videos,
/// details) sends it back for approval. Send `If-Match` with the ETag from
/// the last read to avoid overwriting someone else's change (412 if stale).
#[utoipa::path(patch, path = "/listings/{id}", tag = "listings", security(("bearer" = [])),
    params(("id" = Uuid, Path), ("If-Match" = Option<String>, Header, description = "ETag from the last read")),
    request_body = UpdateListing,
    responses((status = 200, description = "Updated", body = Listing),
              (status = 403, description = "Not allowed", body = crate::error::Problem),
              (status = 412, description = "`listing_changed`: reload and retry", body = crate::error::Problem)))]
async fn update_listing(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<UpdateListing>,
) -> ApiResult<Response> {
    let f = facts::listing(&state.db, id).await?;
    facts::require(&user, &Action::EditListing(&f))?;

    let mut tx = state.db.begin().await?;
    let (kind, updated_at): (String, OffsetDateTime) =
        sqlx::query_as("SELECT kind::text, updated_at FROM listings WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    if let Some(expected) = headers.get(header::IF_MATCH).and_then(|v| v.to_str().ok())
        && expected != etag(updated_at)
    {
        return Err(ApiError::Status(
            StatusCode::PRECONDITION_FAILED,
            "listing_changed",
        ));
    }

    let title = body.title.as_deref().map(validate_title).transpose()?;
    let description = body
        .description
        .as_deref()
        .map(validate_description)
        .transpose()?;
    let videos = body
        .youtube_urls
        .as_deref()
        .map(validate_videos)
        .transpose()?;
    let price = body.price.map(validate_price).transpose()?;
    let loc = body.location.map(|l| l.validate("location")).transpose()?;
    if body.commune_id.is_some() && body.wilaya_code.is_none() {
        return Err(ApiError::field("wilaya_code", "required"));
    }
    if let Some(w) = body.wilaya_code {
        validate_place(&mut *tx, w, body.commune_id).await?;
    }
    if let Some(d) = &body.details {
        if Some(d.kind()) != Kind::parse(&kind) {
            return Err(ApiError::field("details.kind", "cannot_change"));
        }
        validate_details(&mut tx, d).await?;
        write_details(&mut tx, id, d).await?;
    }
    if let Some(ids) = &body.media_ids {
        check_media_ids(ids)?;
        // Photos already on the Listing may come from another manager.
        let ok: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM media m WHERE m.id = ANY($1)
               AND (m.owner_user_id = $2 OR EXISTS (SELECT 1 FROM listing_media lm WHERE lm.listing_id = $3 AND lm.media_id = m.id))",
        )
        .bind(ids)
        .bind(user.id)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if ok != ids.len() as i64 {
            return Err(ApiError::field("media_ids", "unknown_media"));
        }
        write_media(&mut tx, id, ids).await?;
    }
    let needs_review = title.is_some()
        || description.is_some()
        || videos.is_some()
        || body.details.is_some()
        || body.media_ids.is_some();

    sqlx::query(
        "UPDATE listings SET
            title = COALESCE($2, title),
            description = COALESCE($3, description),
            wilaya_code = COALESCE($4, wilaya_code),
            commune_id = CASE WHEN $4::smallint IS NULL THEN commune_id ELSE $5 END,
            location = COALESCE(ST_SetSRID(ST_MakePoint($7, $6), 4326)::geography, location),
            price_dzd_centimes = CASE WHEN $8 THEN $9 ELSE price_dzd_centimes END,
            price_unit = CASE WHEN $8 THEN $10 ELSE price_unit END,
            negotiable = COALESCE($11, negotiable),
            youtube_video_ids = COALESCE($12, youtube_video_ids),
            status = CASE WHEN $13 THEN 'pending' ELSE status END,
            rejection_reason = CASE WHEN $13 THEN NULL ELSE rejection_reason END,
            updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(title)
    .bind(description)
    .bind(body.wilaya_code)
    .bind(body.commune_id)
    .bind(loc.map(|l| l.lat))
    .bind(loc.map(|l| l.lng))
    .bind(price.is_some())
    .bind(price.flatten().map(|p| p.dzd_centimes))
    .bind(price.flatten().map(|p| p.unit.as_str()))
    .bind(body.negotiable)
    .bind(videos)
    .bind(needs_review)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let (l, at) = load(&state, &user, id).await?;
    Ok(with_etag(StatusCode::OK, l, at))
}

/// Archive a Listing (hidden everywhere; open requests on it are cancelled).
#[utoipa::path(delete, path = "/listings/{id}", tag = "listings", security(("bearer" = [])),
    params(("id" = Uuid, Path)),
    responses((status = 204, description = "Archived"),
              (status = 403, description = "Not allowed", body = crate::error::Problem)))]
async fn archive_listing(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let f = facts::listing(&state.db, id).await?;
    facts::require(&user, &Action::EditListing(&f))?;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE listings SET status = 'archived' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for table in ["inspection_requests", "pre_orders", "listing_inquiries"] {
        sqlx::query(&format!(
            "UPDATE {table} SET status = 'cancelled', decided_at = now()
             WHERE listing_id = $1 AND status IN ('pending', 'accepted')"
        ))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
