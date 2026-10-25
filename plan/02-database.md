# 02 — Database: PostgreSQL 17 + PostGIS

Goal: a normalized schema expressed as sqlx migrations in `server/migrations/`, plus seed data.
Legacy Mongo models (`legacy/backend/src/models/*`) are the reference for fields; this schema
fixes their problems (embedded arrays, duplicate `User`/`Farmer`, strings for everything).

## 2.1 Extensions and enums (migration `0001_init`)
```sql
CREATE EXTENSION IF NOT EXISTS postgis;
CREATE EXTENSION IF NOT EXISTS pg_trgm;      -- fuzzy search on names/titles
CREATE EXTENSION IF NOT EXISTS unaccent;
CREATE TYPE user_role        AS ENUM ('farmer','agent','buyer');
CREATE TYPE listing_kind     AS ENUM ('crop','land','equipment');
CREATE TYPE listing_intent   AS ENUM ('offer','wanted');
CREATE TYPE deal_type        AS ENUM ('sale','rent','partnership');
CREATE TYPE moderation       AS ENUM ('pending','approved','rejected','archived');
CREATE TYPE crop_stage       AS ENUM ('seeds','growth','flowering','ready','harvested');
CREATE TYPE request_status   AS ENUM ('pending','accepted','rejected','completed','cancelled');
CREATE TYPE mandate_status   AS ENUM ('requested','active','declined','ended');
```
Admins are **not** a role: `users.is_admin boolean` + `admin_level smallint` (1 = moderator, 2 = super).

## 2.2 Geography (migration `0002_geo`)
- `wilayas(code smallint PK, name_ar, name_fr, centroid geography(Point,4326))` — 58 rows.
- `communes(id int PK, wilaya_code FK, name_ar, name_fr, centroid geography(Point))` — ~1541 rows.
- Seed from `server/seed-data/wilayas-communes.txt`; write a Rust `xtask` (`cargo xtask seed-geo`) that parses it and inserts. If the file lacks coordinates, use a public dataset (e.g. the open `algeria-cities` JSON on GitHub) and cite it in the task output.

## 2.3 People (migration `0003_people`)
- `users(id uuid PK, phone text UNIQUE NOT NULL /* E.164 +213… */, google_sub text UNIQUE, display_name, avatar_media_id, role user_role, wilaya_code, commune_id, location geography(Point), locale text default 'ar', is_admin, admin_level, is_blocked, created_at, updated_at, deleted_at)`.
- `farmer_profiles(id uuid PK, user_id uuid UNIQUE NULL /* null = farmer without login, managed by agent */, created_by_agent_id uuid NULL, display_name, phone, wilaya_code, commune_id, location, bio, trust_score smallint default 0, deals_completed int default 0)`.
- `agent_profiles(user_id PK, service_radius_km smallint default 50, bio, verified boolean default false)` — `users.location` + radius drives "agents near me".
- `mandates(id, farmer_id FK farmer_profiles, agent_id FK users, status mandate_status, commission_pct numeric(4,2) NULL, requested_at, decided_at, ended_at)`; **partial unique index** `ON mandates(farmer_id) WHERE status='active'` enforces one active Agent per Farmer.

## 2.4 Listings (migration `0004_listings`) — one table + per-kind detail tables
- `listings(id, kind listing_kind, intent listing_intent, owner_user_id, farmer_id NULL, posted_by_agent_id NULL, title, description, wilaya_code, commune_id, location geography(Point) NULL, price_dzd_centimes bigint NULL, price_unit text /* 'per_kg','total','per_month','per_day','per_hectare' */, negotiable bool, status moderation default 'pending', rejection_reason, cover_media_id, youtube_video_ids text[] default '{}', search tsvector GENERATED, created_at, updated_at, approved_at, client_ref uuid UNIQUE /* offline idempotency */)`.
- `crop_details(listing_id PK FK, crop_type_id FK, stage crop_stage, planting_date date, expected_harvest date, estimated_quantity_kg int, market_target text)`.
- `land_details(listing_id PK, area_m2 int, deal_type deal_type, water_source text[], soil text, has_documents bool, features text[])` (partnership allowed).
- `equipment_details(listing_id PK, equipment_type_id FK, deal_type deal_type CHECK (deal_type <> 'partnership'), condition text, year smallint)`.
- `listing_media(listing_id, media_id, position smallint, PRIMARY KEY(listing_id, media_id))`.
- Catalogs (replace legacy `Config`): `crop_types(id, key, name_ar, name_fr, emoji, icon_media_id, sort, active)`, `equipment_types(...)`, seeded from `server/seed-data/crop-types` / `equipment-types` folders.
- Indexes: `GIST(location)`, `(kind,intent,status,created_at DESC)`, `(wilaya_code,kind,status)`, `GIN(search)`, `GIN(title gin_trgm_ops)`.
- CHECK: `kind='crop' ⇒ intent` may be `offer` or `wanted` (Buyer wanting a crop); `farmer_id` required when `kind='crop' AND intent='offer'`.

## 2.5 Interactions (migration `0005_interactions`)
- `inspection_requests(id, listing_id, buyer_id, proposed_date date NULL, note, status request_status, created_at, decided_at)`.
- `pre_orders(id, listing_id, buyer_id, quantity_kg int, price_per_kg_centimes bigint, note, status request_status, created_at, decided_at)`.
- `listing_inquiries(id, listing_id, from_user_id, note, status, ...)` — generic "I'm interested" for Land/Equipment and for responding to Wanted listings (replaces legacy `ConnectionRequest`).
- `reviews(id, author_id, subject_user_id NULL, subject_farmer_id NULL, related_request_id, rating smallint CHECK 1..5, comment, created_at)` — only allowed after a `completed` request (enforced in domain + unique per request/author).
- Contact reveal rule (domain, not SQL): phone of the counter-party is returned only when the related request is `accepted` or `completed`.

## 2.6 Platform (migration `0006_platform`)
- `media(id, owner_user_id, kind 'image', storage_key, width, height, blurhash text, bytes int, variants jsonb, created_at)`.
- `otp_challenges(id, phone, code_hash, attempts smallint, expires_at, consumed_at, ip inet)`.
- `refresh_tokens(id, user_id, token_hash, device_id, expires_at, revoked_at, replaced_by)`.
- `devices(id, user_id, platform, fcm_token UNIQUE, app_version, last_seen_at)`.
- `notifications(id, user_id, type text, payload jsonb, read_at, created_at)` + index `(user_id, created_at DESC)`.
- `knowledge_posts(id, author_id, topic, content, verified, created_at)` (legacy LocalKnowledge).
- `app_releases(version_code int PK, version_name, apk_media_key, sha256, min_supported_code, notes_ar, notes_fr, released_at)`.
- `audit_log(id, actor_id, action, entity, entity_id, data jsonb, at)` for admin actions.

## 2.7 Seed + fixtures
`cargo xtask seed` (idempotent): geo, catalogs, one admin (phone from env `SEED_ADMIN_PHONE`), and with `--demo`: 5 agents, 30 farmers, 120 listings across wilayas with images from `seed-data`.

**Acceptance:** `just db-reset` runs all migrations + seed in < 30 s; `sqlx migrate run` is idempotent; `cargo sqlx prepare` output committed (`.sqlx/`) so builds work offline; a test proves the one-active-mandate index rejects a second active mandate.
