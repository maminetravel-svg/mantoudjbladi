//! Requests on Listings (Inspection Requests, Pre-orders, inquiries) and reviews.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use domain::{
    phone::whatsapp_url,
    policy::Action,
    request::{RequestAction, RequestStatus, Side},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use time::{Date, OffsetDateTime};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser, Page, Pagination},
    facts,
    notify::{self, kind},
};

/// A Buyer may have this many pending requests across all Listings.
const MAX_PENDING_PER_SENDER: i64 = 20;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_inspection))
        .routes(routes!(create_pre_order))
        .routes(routes!(create_inquiry))
        .routes(routes!(incoming))
        .routes(routes!(outgoing))
        .routes(routes!(accept_request))
        .routes(routes!(reject_request))
        .routes(routes!(complete_request))
        .routes(routes!(cancel_request))
        .routes(routes!(create_review, list_reviews))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RequestType {
    Inspection,
    PreOrder,
    Inquiry,
}

impl RequestType {
    fn table(self) -> &'static str {
        match self {
            Self::Inspection => "inspection_requests",
            Self::PreOrder => "pre_orders",
            Self::Inquiry => "listing_inquiries",
        }
    }
    fn sender_col(self) -> &'static str {
        match self {
            Self::Inquiry => "from_user_id",
            _ => "buyer_id",
        }
    }
    fn parse(s: &str) -> Option<Self> {
        match s {
            "inspection" => Some(Self::Inspection),
            "pre_order" => Some(Self::PreOrder),
            "inquiry" => Some(Self::Inquiry),
            _ => None,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Contact {
    pub name: Option<String>,
    pub phone_e164: String,
    pub call_url: String,
    pub whatsapp_url: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RequestView {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: RequestType,
    pub listing_id: Uuid,
    pub listing_title: String,
    /// `pending`, `accepted`, `rejected`, `completed` or `cancelled`.
    pub status: String,
    pub from_user_id: Uuid,
    pub from_name: Option<String>,
    pub quantity_kg: Option<i32>,
    pub price_per_kg_centimes: Option<i64>,
    #[schema(value_type = Option<String>, format = Date)]
    pub proposed_date: Option<Date>,
    pub note: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// The other side's phone, shown once the request is accepted.
    pub contact: Option<Contact>,
    /// Whether the signed-in user has already reviewed this (completed) request.
    pub reviewed: bool,
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    #[sqlx(rename = "type")]
    kind: String,
    listing_id: Uuid,
    listing_title: String,
    status: String,
    from_user_id: Uuid,
    from_name: Option<String>,
    from_phone: String,
    owner_name: Option<String>,
    owner_phone: String,
    quantity_kg: Option<i32>,
    price_per_kg_centimes: Option<i64>,
    proposed_date: Option<Date>,
    note: Option<String>,
    created_at: OffsetDateTime,
    reviewed: bool,
}

const SELECT: &str = "
    SELECT r.id, r.type, r.listing_id, l.title AS listing_title, r.status::text AS status,
           r.from_user_id, s.display_name AS from_name, s.phone AS from_phone,
           o.display_name AS owner_name, o.phone AS owner_phone,
           r.quantity_kg, r.price_per_kg_centimes, r.proposed_date, r.note, r.created_at,
           EXISTS (SELECT 1 FROM reviews v WHERE v.related_request_id = r.id AND v.author_id = $1) AS reviewed
    FROM listing_requests r
    JOIN listings l ON l.id = r.listing_id
    JOIN users s ON s.id = r.from_user_id
    JOIN users o ON o.id = l.owner_user_id";

fn contact(name: Option<String>, phone: String) -> Contact {
    Contact {
        name,
        call_url: format!("tel:{phone}"),
        whatsapp_url: whatsapp_url(&phone),
        phone_e164: phone,
    }
}

impl Row {
    /// As seen by `viewer`: the sender sees the Listing poster's contact,
    /// the Listing side sees the sender's.
    fn view(self, viewer: Uuid) -> RequestView {
        let status = RequestStatus::parse(&self.status).expect("valid status");
        let contact = status.reveals_contact().then(|| {
            if viewer == self.from_user_id {
                contact(self.owner_name, self.owner_phone)
            } else {
                contact(self.from_name.clone(), self.from_phone)
            }
        });
        RequestView {
            id: self.id,
            kind: RequestType::parse(&self.kind).expect("valid type"),
            listing_id: self.listing_id,
            listing_title: self.listing_title,
            status: self.status,
            from_user_id: self.from_user_id,
            from_name: self.from_name,
            quantity_kg: self.quantity_kg,
            price_per_kg_centimes: self.price_per_kg_centimes,
            proposed_date: self.proposed_date,
            note: self.note,
            created_at: self.created_at,
            contact,
            reviewed: self.reviewed,
        }
    }
}

async fn load(state: &AppState, viewer: Uuid, id: Uuid) -> ApiResult<RequestView> {
    let row: Row = sqlx::query_as(&format!("{SELECT} WHERE r.id = $2"))
        .bind(viewer)
        .bind(id)
        .fetch_one(&state.db)
        .await?;
    Ok(row.view(viewer))
}

fn validate_note(note: Option<String>) -> ApiResult<Option<String>> {
    match note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()) {
        Some(n) if n.chars().count() > 1000 => Err(ApiError::field("note", "too_long")),
        n => Ok(n),
    }
}

/// Checks shared by every new request; returns the Listing's kind and intent.
async fn precheck(
    state: &AppState,
    user: &AuthUser,
    listing_id: Uuid,
) -> ApiResult<(String, String)> {
    let f = facts::listing(&state.db, listing_id).await?;
    facts::require(user, &Action::SendRequest(&f))?;
    let (kind, intent, status): (String, String, String) =
        sqlx::query_as("SELECT kind::text, intent::text, status::text FROM listings WHERE id = $1")
            .bind(listing_id)
            .fetch_one(&state.db)
            .await?;
    if status != "approved" {
        return Err(ApiError::NotFound);
    }
    let pending: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM listing_requests WHERE from_user_id = $1 AND status = 'pending'",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await?;
    if pending >= MAX_PENDING_PER_SENDER {
        return Err(ApiError::Status(
            StatusCode::TOO_MANY_REQUESTS,
            "too_many_pending_requests",
        ));
    }
    Ok((kind, intent))
}

/// Inserts via `insert` (which must bind `$1` id, `$2` listing, `$3` sender),
/// then notifies the Listing's managers.
async fn finish_create(
    state: &AppState,
    user: &AuthUser,
    listing_id: Uuid,
    rtype: RequestType,
    insert: sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments>,
    id: Uuid,
) -> ApiResult<(StatusCode, Json<RequestView>)> {
    let mut tx = state.db.begin().await?;
    match insert.execute(&mut *tx).await {
        Err(sqlx::Error::Database(d)) if d.code().as_deref() == Some("23505") => {
            return Err(ApiError::Conflict("request_already_pending"));
        }
        r => r?,
    };
    let managers: Vec<Uuid> = sqlx::query_scalar("SELECT listing_managers($1)")
        .bind(listing_id)
        .fetch_all(&mut *tx)
        .await?;
    for m in managers {
        notify::send(
            &mut *tx,
            m,
            kind::REQUEST_RECEIVED,
            json!({ "request_id": id, "request_type": rtype, "listing_id": listing_id }),
        )
        .await?;
    }
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(load(state, user.id, id).await?)))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewInspection {
    #[schema(value_type = Option<String>, format = Date)]
    pub proposed_date: Option<Date>,
    pub note: Option<String>,
}

/// Ask to visit a Crop in the field.
#[utoipa::path(post, path = "/listings/{id}/inspection-requests", tag = "requests", security(("bearer" = [])),
    params(("id" = Uuid, Path)), request_body = NewInspection,
    responses(
        (status = 201, description = "Sent", body = RequestView),
        (status = 409, description = "`request_already_pending`", body = crate::error::Problem),
        (status = 422, description = "`crop_offers_only` or invalid input", body = crate::error::Problem),
        (status = 429, description = "`too_many_pending_requests`", body = crate::error::Problem),
    ))]
async fn create_inspection(
    State(state): State<AppState>,
    user: AuthUser,
    Path(listing_id): Path<Uuid>,
    ApiJson(body): ApiJson<NewInspection>,
) -> ApiResult<(StatusCode, Json<RequestView>)> {
    let (kind, intent) = precheck(&state, &user, listing_id).await?;
    if kind != "crop" || intent != "offer" {
        return Err(ApiError::field("listing", "crop_offers_only"));
    }
    if body
        .proposed_date
        .is_some_and(|d| d < OffsetDateTime::now_utc().date())
    {
        return Err(ApiError::field("proposed_date", "in_the_past"));
    }
    let note = validate_note(body.note)?;
    let id = Uuid::now_v7();
    let q = sqlx::query(
        "INSERT INTO inspection_requests (id, listing_id, buyer_id, proposed_date, note) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(listing_id)
    .bind(user.id)
    .bind(body.proposed_date)
    .bind(note);
    finish_create(&state, &user, listing_id, RequestType::Inspection, q, id).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewPreOrder {
    pub quantity_kg: i32,
    /// Offered price in DZD centimes per kg.
    pub price_per_kg_centimes: i64,
    pub note: Option<String>,
}

/// Offer to buy a quantity of a Crop at a price per kg.
#[utoipa::path(post, path = "/listings/{id}/pre-orders", tag = "requests", security(("bearer" = [])),
    params(("id" = Uuid, Path)), request_body = NewPreOrder,
    responses(
        (status = 201, description = "Sent", body = RequestView),
        (status = 409, description = "`request_already_pending`", body = crate::error::Problem),
        (status = 422, description = "`crop_offers_only` or invalid input", body = crate::error::Problem),
        (status = 429, description = "`too_many_pending_requests`", body = crate::error::Problem),
    ))]
async fn create_pre_order(
    State(state): State<AppState>,
    user: AuthUser,
    Path(listing_id): Path<Uuid>,
    ApiJson(body): ApiJson<NewPreOrder>,
) -> ApiResult<(StatusCode, Json<RequestView>)> {
    let (kind, intent) = precheck(&state, &user, listing_id).await?;
    if kind != "crop" || intent != "offer" {
        return Err(ApiError::field("listing", "crop_offers_only"));
    }
    if body.quantity_kg <= 0 {
        return Err(ApiError::field("quantity_kg", "must_be_positive"));
    }
    if body.price_per_kg_centimes < 0 {
        return Err(ApiError::field("price_per_kg_centimes", "negative"));
    }
    let note = validate_note(body.note)?;
    let id = Uuid::now_v7();
    let q = sqlx::query(
        "INSERT INTO pre_orders (id, listing_id, buyer_id, quantity_kg, price_per_kg_centimes, note)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(listing_id)
    .bind(user.id)
    .bind(body.quantity_kg)
    .bind(body.price_per_kg_centimes)
    .bind(note);
    finish_create(&state, &user, listing_id, RequestType::PreOrder, q, id).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewInquiry {
    pub note: Option<String>,
}

/// "I'm interested": on Land and Equipment Offers, and on any Wanted Listing.
#[utoipa::path(post, path = "/listings/{id}/inquiries", tag = "requests", security(("bearer" = [])),
    params(("id" = Uuid, Path)), request_body = NewInquiry,
    responses(
        (status = 201, description = "Sent", body = RequestView),
        (status = 409, description = "`request_already_pending`", body = crate::error::Problem),
        (status = 422, description = "`use_pre_order_or_inspection` for Crop Offers", body = crate::error::Problem),
        (status = 429, description = "`too_many_pending_requests`", body = crate::error::Problem),
    ))]
async fn create_inquiry(
    State(state): State<AppState>,
    user: AuthUser,
    Path(listing_id): Path<Uuid>,
    ApiJson(body): ApiJson<NewInquiry>,
) -> ApiResult<(StatusCode, Json<RequestView>)> {
    let (kind, intent) = precheck(&state, &user, listing_id).await?;
    if kind == "crop" && intent == "offer" {
        return Err(ApiError::field("listing", "use_pre_order_or_inspection"));
    }
    let note = validate_note(body.note)?;
    let id = Uuid::now_v7();
    let q = sqlx::query("INSERT INTO listing_inquiries (id, listing_id, from_user_id, note) VALUES ($1, $2, $3, $4)")
        .bind(id)
        .bind(listing_id)
        .bind(user.id)
        .bind(note);
    finish_create(&state, &user, listing_id, RequestType::Inquiry, q, id).await
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListQuery {
    /// Filter by status, e.g. `pending`.
    pub status: Option<String>,
}

async fn list(
    state: &AppState,
    user: &AuthUser,
    which: &str,
    q: ListQuery,
    page: Pagination,
) -> ApiResult<Json<Page<RequestView>>> {
    if let Some(s) = &q.status
        && RequestStatus::parse(s).is_none()
    {
        return Err(ApiError::field("status", "invalid"));
    }
    let limit = page.limit();
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "{SELECT} WHERE {which}
           AND ($2::text IS NULL OR r.status::text = $2)
           AND ($3::uuid IS NULL OR r.id < $3)
         ORDER BY r.id DESC LIMIT $4"
    ))
    .bind(user.id)
    .bind(q.status)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .fetch_all(&state.db)
    .await?;
    let items = rows.into_iter().map(|r| r.view(user.id)).collect();
    Ok(Json(Page::from_rows(items, limit, |r: &RequestView| r.id)))
}

/// Requests on Listings the signed-in user manages, newest first.
#[utoipa::path(get, path = "/requests/incoming", tag = "requests", security(("bearer" = [])),
    params(ListQuery, Pagination),
    responses((status = 200, description = "Incoming requests", body = Page<RequestView>)))]
async fn incoming(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
    page: Pagination,
) -> ApiResult<Json<Page<RequestView>>> {
    list(
        &state,
        &user,
        "$1 IN (SELECT listing_managers(r.listing_id))",
        q,
        page,
    )
    .await
}

/// Requests the signed-in user sent, newest first.
#[utoipa::path(get, path = "/requests/outgoing", tag = "requests", security(("bearer" = [])),
    params(ListQuery, Pagination),
    responses((status = 200, description = "Outgoing requests", body = Page<RequestView>)))]
async fn outgoing(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListQuery>,
    page: Pagination,
) -> ApiResult<Json<Page<RequestView>>> {
    list(&state, &user, "r.from_user_id = $1", q, page).await
}

async fn transition(
    state: &AppState,
    user: &AuthUser,
    rtype: RequestType,
    id: Uuid,
    action: RequestAction,
) -> ApiResult<RequestView> {
    if user.actor.blocked {
        return Err(ApiError::Forbidden);
    }
    let mut tx = state.db.begin().await?;
    let row: Option<(String, Uuid, Uuid)> = sqlx::query_as(&format!(
        "SELECT status::text, listing_id, {} FROM {} WHERE id = $1 FOR UPDATE",
        rtype.sender_col(),
        rtype.table()
    ))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (status, listing_id, sender) = row.ok_or(ApiError::NotFound)?;
    let managers: Vec<Uuid> = sqlx::query_scalar("SELECT listing_managers($1)")
        .bind(listing_id)
        .fetch_all(&mut *tx)
        .await?;
    let side = if sender == user.id {
        Side::Sender
    } else if managers.contains(&user.id) {
        Side::Listing
    } else {
        return Err(ApiError::NotFound);
    };
    let next = RequestStatus::parse(&status)
        .and_then(|s| s.apply(action, side))
        .ok_or(ApiError::Conflict("request_invalid_transition"))?;
    sqlx::query(&format!(
        "UPDATE {} SET status = $2::request_status, decided_at = now() WHERE id = $1",
        rtype.table()
    ))
    .bind(id)
    .bind(next.as_str())
    .execute(&mut *tx)
    .await?;

    if next == RequestStatus::Completed {
        sqlx::query(
            "UPDATE farmer_profiles SET deals_completed = deals_completed + 1
             WHERE id = (SELECT farmer_id FROM listings WHERE id = $1)",
        )
        .bind(listing_id)
        .execute(&mut *tx)
        .await?;
    }

    let k = match next {
        RequestStatus::Accepted => kind::REQUEST_ACCEPTED,
        RequestStatus::Rejected => kind::REQUEST_REJECTED,
        RequestStatus::Completed => kind::REQUEST_COMPLETED,
        _ => kind::REQUEST_CANCELLED,
    };
    let recipients: Vec<Uuid> = match side {
        Side::Listing => vec![sender],
        Side::Sender => managers,
    };
    let payload = json!({ "request_id": id, "request_type": rtype, "listing_id": listing_id });
    for r in recipients {
        notify::send(&mut *tx, r, k, payload.clone()).await?;
    }
    tx.commit().await?;
    load(state, user.id, id).await
}

macro_rules! transition_handler {
    ($name:ident, $action:expr, $path:literal, $doc:literal) => {
        #[doc = $doc]
        #[utoipa::path(post, path = $path, tag = "requests", security(("bearer" = [])),
            params(("type" = RequestType, Path), ("id" = Uuid, Path)),
            responses(
                (status = 200, description = "Updated", body = RequestView),
                (status = 404, description = "Not found or not yours", body = crate::error::Problem),
                (status = 409, description = "`request_invalid_transition`", body = crate::error::Problem),
            ))]
        async fn $name(
            State(state): State<AppState>,
            user: AuthUser,
            Path((rtype, id)): Path<(RequestType, Uuid)>,
        ) -> ApiResult<Json<RequestView>> {
            Ok(Json(transition(&state, &user, rtype, id, $action).await?))
        }
    };
}

transition_handler!(
    accept_request,
    RequestAction::Accept,
    "/requests/{type}/{id}/accept",
    "The Listing side accepts; both sides then see each other's phone."
);
transition_handler!(
    reject_request,
    RequestAction::Reject,
    "/requests/{type}/{id}/reject",
    "The Listing side rejects."
);
transition_handler!(
    complete_request,
    RequestAction::Complete,
    "/requests/{type}/{id}/complete",
    "The Listing side marks an accepted request done; both sides may then review."
);
transition_handler!(
    cancel_request,
    RequestAction::Cancel,
    "/requests/{type}/{id}/cancel",
    "The sender withdraws a pending or accepted request."
);

// ---------------------------------------------------------------- Reviews

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewReview {
    pub request_type: RequestType,
    pub request_id: Uuid,
    /// 1..=5
    pub rating: i16,
    pub comment: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct Review {
    pub id: Uuid,
    pub author_id: Uuid,
    pub author_name: Option<String>,
    pub rating: i16,
    pub comment: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// Review the other side of a completed request. The sender reviews the
/// Farmer (or the poster when there is no Farmer); the Listing side reviews
/// the sender.
#[utoipa::path(post, path = "/reviews", tag = "requests", security(("bearer" = [])), request_body = NewReview,
    responses(
        (status = 201, description = "Posted", body = Review),
        (status = 409, description = "`already_reviewed` or `request_not_completed`", body = crate::error::Problem),
    ))]
async fn create_review(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<NewReview>,
) -> ApiResult<(StatusCode, Json<Review>)> {
    if !(1..=5).contains(&body.rating) {
        return Err(ApiError::field("rating", "out_of_range"));
    }
    let comment =
        validate_note(body.comment).map_err(|_| ApiError::field("comment", "too_long"))?;
    let mut tx = state.db.begin().await?;
    let row: Option<(String, Uuid, Uuid, Option<Uuid>)> = sqlx::query_as(&format!(
        "SELECT r.status::text, r.{sender}, l.owner_user_id, l.farmer_id
         FROM {table} r JOIN listings l ON l.id = r.listing_id WHERE r.id = $1",
        sender = body.request_type.sender_col(),
        table = body.request_type.table()
    ))
    .bind(body.request_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (status, sender, owner, farmer_id) = row.ok_or(ApiError::NotFound)?;
    let listing_id: Uuid = sqlx::query_scalar(&format!(
        "SELECT listing_id FROM {} WHERE id = $1",
        body.request_type.table()
    ))
    .bind(body.request_id)
    .fetch_one(&mut *tx)
    .await?;
    let managers: Vec<Uuid> = sqlx::query_scalar("SELECT listing_managers($1)")
        .bind(listing_id)
        .fetch_all(&mut *tx)
        .await?;
    // (subject user, subject farmer)
    let (subject_user, subject_farmer) = if user.id == sender {
        match farmer_id {
            Some(f) => (None, Some(f)),
            None => (Some(owner), None),
        }
    } else if managers.contains(&user.id) {
        (Some(sender), None)
    } else {
        return Err(ApiError::NotFound);
    };
    if status != "completed" {
        return Err(ApiError::Conflict("request_not_completed"));
    }
    let id = Uuid::now_v7();
    let res = sqlx::query(
        "INSERT INTO reviews (id, author_id, subject_user_id, subject_farmer_id, related_request_id, rating, comment)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user.id)
    .bind(subject_user)
    .bind(subject_farmer)
    .bind(body.request_id)
    .bind(body.rating)
    .bind(&comment)
    .execute(&mut *tx)
    .await;
    match res {
        Err(sqlx::Error::Database(d)) if d.code().as_deref() == Some("23505") => {
            return Err(ApiError::Conflict("already_reviewed"));
        }
        r => r?,
    };
    // Trust score = average rating on a 0..=100 scale.
    if let Some(f) = subject_farmer {
        sqlx::query(
            "UPDATE farmer_profiles SET trust_score =
                 (SELECT round(avg(rating) * 20)::smallint FROM reviews WHERE subject_farmer_id = $1)
             WHERE id = $1",
        )
        .bind(f)
        .execute(&mut *tx)
        .await?;
    }
    let notify_to: Option<Uuid> = match (subject_user, subject_farmer) {
        (Some(u), _) => Some(u),
        (None, Some(f)) => {
            sqlx::query_scalar("SELECT user_id FROM farmer_profiles WHERE id = $1")
                .bind(f)
                .fetch_one(&mut *tx)
                .await?
        }
        _ => None,
    };
    if let Some(to) = notify_to {
        notify::send(
            &mut *tx,
            to,
            kind::REVIEW_RECEIVED,
            json!({ "review_id": id }),
        )
        .await?;
    }
    tx.commit().await?;
    let review: Review = sqlx::query_as(
        "SELECT v.id, v.author_id, u.display_name AS author_name, v.rating, v.comment, v.created_at
         FROM reviews v JOIN users u ON u.id = v.author_id WHERE v.id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;
    Ok((StatusCode::CREATED, Json(review)))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReviewsQuery {
    pub user_id: Option<Uuid>,
    pub farmer_id: Option<Uuid>,
}

/// Reviews about a user or a Farmer, newest first.
#[utoipa::path(get, path = "/reviews", tag = "requests", security(()),
    params(ReviewsQuery, Pagination),
    responses((status = 200, description = "Reviews", body = Page<Review>),
              (status = 422, description = "Give exactly one of user_id or farmer_id", body = crate::error::Problem)))]
async fn list_reviews(
    State(state): State<AppState>,
    Query(q): Query<ReviewsQuery>,
    page: Pagination,
) -> ApiResult<Json<Page<Review>>> {
    if q.user_id.is_some() == q.farmer_id.is_some() {
        return Err(ApiError::field("user_id", "exactly_one_subject"));
    }
    let limit = page.limit();
    let rows: Vec<Review> = sqlx::query_as(
        "SELECT v.id, v.author_id, u.display_name AS author_name, v.rating, v.comment, v.created_at
         FROM reviews v JOIN users u ON u.id = v.author_id
         WHERE (v.subject_user_id = $1 OR v.subject_farmer_id = $2) AND ($3::uuid IS NULL OR v.id < $3)
         ORDER BY v.id DESC LIMIT $4",
    )
    .bind(q.user_id)
    .bind(q.farmer_id)
    .bind(page.cursor_id()?)
    .bind(limit + 1)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(Page::from_rows(rows, limit, |r| r.id)))
}
