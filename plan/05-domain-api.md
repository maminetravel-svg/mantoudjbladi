# 05 — Domain API

All endpoints under `/v1`, documented with `#[utoipa::path]`, tested with `#[sqlx::test]`.
Use Glossary terms in paths and schemas.

## 5.1 Reference data (public, cache 1 day)
`GET /geo/wilayas`, `GET /geo/wilayas/{code}/communes`, `GET /catalog/crop-types`, `GET /catalog/equipment-types`.

## 5.2 Farmers & Agents
- `POST /farmers` (Agent creates a farmer profile without login; auto-creates an **active Mandate** for that Agent).
- `GET /farmers/{id}`, `PATCH /farmers/{id}`, `GET /agents/me/farmers?cursor=`.
- `POST /farmers/{id}/claim` — when a Farmer later logs in with the same phone, offer to link the existing profile (OTP-verified phone must match).
- **Agents near me:** `GET /agents/nearby?lat&lng&radius_km=50` → `ST_DWithin(users.location, point, radius)` ordered by distance, includes `distance_km`, rating, farmers count, verified badge. Fallback when no location: same wilaya.

## 5.3 Mandates
State machine in `domain::mandate`: `requested → active | declined`, `active → ended`.
- `POST /mandates {agent_id, commission_pct?}` (Farmer), `POST /mandates/{id}/accept|decline` (Agent), `POST /mandates/{id}/end` (Farmer or Agent), `GET /mandates/me`.
- Accepting when the Farmer already has an active Mandate → `409 mandate_already_active`.
- Ending a Mandate keeps existing listings with the Farmer; the Agent loses edit rights.

## 5.4 Listings
- `POST /listings` body = discriminated union on `kind` (`crop|land|equipment`) with `intent` (`offer|wanted`) and per-kind details; includes `client_ref` (uuid) for idempotent offline sync — repeating the same `client_ref` returns the existing listing (200, not 201).
- `GET /listings?kind&intent&wilaya&commune&crop_type&deal_type&min_price&max_price&near=lat,lng&radius_km&q&sort=recent|nearest|price&cursor&limit` — only `approved` for the public; owners see their own of any status via `GET /listings/mine`.
- `GET /listings/{id}` (includes media variants, YouTube IDs, owner card *without phone*), `PATCH /listings/{id}` (edit → back to `pending` if title/description/media changed), `DELETE /listings/{id}` (archive).
- `GET /listings/map?bbox=…&kind=` → lightweight GeoJSON FeatureCollection (id, kind, price, cover thumb) for map clustering; cap 2000 points.
- Search: `websearch_to_tsquery('simple', unaccent(q))` + trigram fallback for typos in Arabic/French.

## 5.5 Requests on listings
- Crop offers: `POST /listings/{id}/inspection-requests`, `POST /listings/{id}/pre-orders`.
- Land/Equipment offers and any Wanted listing: `POST /listings/{id}/inquiries`.
- Owner side: `GET /requests/incoming`, `POST /requests/{type}/{id}/accept|reject|complete`; Buyer side: `GET /requests/outgoing`, `POST …/cancel`.
- On `accepted`: both sides receive `contact` object `{name, phone_e164, whatsapp_url: "https://wa.me/213…"}`.
- On `completed`: both may `POST /reviews`. Update `trust_score`/`deals_completed` in the same transaction.
- Abuse limits: a Buyer max 20 pending requests total; one pending request per listing per Buyer.

## 5.6 Knowledge (legacy LocalKnowledge)
`GET /knowledge?topic&cursor`, `POST /knowledge` (any user; `verified=false` until admin), `POST /admin/knowledge/{id}/verify`.

## 5.7 Admin
- `GET /admin/queue?kind&cursor` (pending listings, oldest first), `POST /admin/listings/{id}/approve`, `POST /admin/listings/{id}/reject {reason}` (reason → notification to owner, i18n key + free text).
- Users: `GET /admin/users?q&role&blocked`, `POST /admin/users/{id}/block|unblock`, `POST /admin/agents/{id}/verify`.
- Catalogs CRUD, `GET /admin/stats` (counts per kind/status/wilaya, signups per day — single SQL with `GROUP BY` + 60 s cache).
- Releases: `POST /admin/releases` (upload APK, see 15).
- Every admin write appends to `audit_log`.

## 5.8 Notifications API
`GET /notifications?cursor`, `POST /notifications/read {ids|all}`, `GET /notifications/unread-count`; `POST /devices {fcm_token, platform, app_version}`; `DELETE /devices/{id}`. (Dispatch logic in 13.)

**Acceptance:** each endpoint has happy-path + permission-denied + validation tests; `GET /listings` with 10k seeded rows p95 < 50 ms (`EXPLAIN ANALYZE` uses indexes, recorded in PR); OpenAPI contains a discriminated `oneOf` for listing details.
