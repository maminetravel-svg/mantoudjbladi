# 00 — Overview: Architecture, Stack, Conventions

## Product in one paragraph

Mantoudj Bladi ("produce of my country") is an Algerian agricultural marketplace. **Farmers** list
**Crops**; **Buyers** send **Inspection Requests** and **Pre-orders**; **Agents** are field
intermediaries a Farmer appoints through a **Mandate** to represent them; anyone can post **Land**
and **Equipment** **Listings** as an **Offer** (sell/rent out/partnership) or **Wanted** (buy/rent);
**Admins** approve Listings and moderate. The app connects the two sides; deals, money and delivery
happen offline. Vocabulary is fixed in `/GLOSSARY.md` — use those exact words in code, UI keys and docs.

## Architecture

```
 ┌───────────────────────┐        HTTPS/JSON (REST, OpenAPI)        ┌──────────────────────────┐
 │ Tauri v2 Android app  │ ───────────────────────────────────────▶ │  api  (Rust, axum)       │
 │  SvelteKit static UI  │                                          │  sqlx ─▶ PostgreSQL 17   │
 │  SQLite offline queue │ ◀── FCM push ── Firebase ◀────────────── │          + PostGIS       │
 └───────────────────────┘                                          │  media worker (images)   │
 ┌───────────────────────┐                                          │  SMS / AI / FCM adapters │
 │ Website (SvelteKit,   │ ── static files ──┐                      └──────────┬───────────────┘
 │ prerendered, AR/FR)   │                   ▼                                 │
 └───────────────────────┘          Caddy (TLS, gzip/br, cache) ◀──────────────┘
                                    /media/*  /tiles/*.pmtiles  /apk/*
```

Everything runs on the single VPS via Docker Compose: `caddy`, `api`, `postgres`, (optional) `pgbackup`.
Storage of images sits behind a `MediaStore` trait so moving to Cloudflare R2 + CDN is a config change.

## Stack (pin exact versions when implementing; verify latest stable on crates.io / npm first)

| Layer | Choice | Notes |
|---|---|---|
| Mobile shell | Tauri **v2** (Android target; iOS later) | `tauri android init`, `tauri android build --apk` |
| UI | **Svelte 5** (runes) + **SvelteKit** `adapter-static` (SPA fallback) | Tauri requires SSR off for app routes |
| CSS | **Tailwind CSS v4** (`@tailwindcss/vite`) | Design tokens via `@theme` |
| i18n | **Paraglide JS** (compile-time, tree-shaken) | `ar` default (RTL), `fr` |
| Data fetching | **TanStack Query for Svelte** + generated client from OpenAPI (`openapi-typescript` + `openapi-fetch`) | typed end to end |
| Maps | **MapLibre GL JS** + **PMTiles** (Protomaps Algeria extract) | served from VPS |
| Local DB | `tauri-plugin-sql` (SQLite) | offline queue + read cache |
| Push | community plugin `tauri-plugin-mobile-push` (FCM) — evaluate vs. writing a tiny custom Tauri plugin | see 13 |
| Backend | **Rust** stable, **axum 0.8.x**, tokio, tower-http | |
| OpenAPI | **utoipa** + **utoipa-axum** + Scalar UI in dev | |
| DB | **PostgreSQL 17 + PostGIS 3.5**, **sqlx** (compile-time checked queries, migrations) | |
| Images | `image` + `fast_image_resize` + `ravif` (AVIF) + `webp` crates, or `libvips` via CLI | see 06 |
| Auth | Phone OTP (SMS adapter) + Google ID token verify; short JWT access + rotating refresh | see 04 |
| Reverse proxy | **Caddy 2** (auto TLS, zstd/br) | replaces nginx + pm2 |
| CI | GitHub Actions | lint, test, build APK, build images |

## Repository layout (target)

```
/
├── apps/
│   ├── mobile/              # SvelteKit + Tauri v2 (src-tauri/ inside)
│   └── web/                 # SvelteKit landing site (prerendered)
├── packages/
│   ├── ui/                  # shared Svelte components + Tailwind theme
│   ├── i18n/                # Paraglide messages ar.json / fr.json
│   └── api-client/          # generated from openapi.json (never hand-edit)
├── server/
│   ├── crates/
│   │   ├── api/             # axum binary: routes, extractors, OpenAPI
│   │   ├── domain/          # pure types + rules (no IO)
│   │   ├── db/              # sqlx repositories
│   │   ├── media/           # image pipeline + MediaStore trait
│   │   ├── adapters/        # sms, ai, push (traits + impls)
│   │   └── jobs/            # background tasks (cleanup, notifications)
│   └── migrations/          # sqlx migrations
├── infra/                   # docker-compose.yml, Caddyfile, backup scripts
├── legacy/                  # old React/Capacitor/Express code, read-only reference, deleted at end
├── docs/adr/                # decisions
├── plan/                    # this plan
├── GLOSSARY.md
└── AGENTS.md                # rules for AI agents working in the repo
```

Tooling: **pnpm workspaces** for JS, **Cargo workspace** for Rust, **just** (`justfile`) as the single
command runner (`just dev`, `just test`, `just gen-api`, `just apk`).

## Cross-cutting conventions (every task must respect these)

1. **Glossary words only.** `Listing`, `Offer`, `Wanted`, `Mandate`, `PreOrder`, `InspectionRequest`, `Wilaya`, `Commune`.
2. **API contract first.** Change a Rust handler → `just gen-api` regenerates `openapi.json` and `packages/api-client`. CI fails if it's stale.
3. **IDs:** UUIDv7 everywhere (sortable). **Time:** `timestamptz`, UTC, ISO-8601 in JSON.
4. **Money:** integer **DZD centimes** (`i64`), never floats. Quantities: integer **kg** or decimal with `numeric`.
5. **Errors:** RFC 9457 `application/problem+json` with a stable `code` the UI maps to an i18n message.
6. **Pagination:** cursor-based (`?cursor=&limit=`), max 50.
7. **Every user-visible string** goes through i18n; no hardcoded Arabic/French in components.
8. **RTL-safe CSS:** logical properties only (`ms-*`, `pe-*`, `start-*`), never `ml-/pr-/left-`.
9. **Performance budgets (fail CI if exceeded):** initial JS ≤ 120 KB gzip for the app shell; LCP < 1.5 s on a mid-range Android over 4G; API p95 < 50 ms for list endpoints at 10k rows.
10. **Security:** no secrets in repo (`.env` only, `.env.example` committed); rate limits on in production; all uploads re-encoded server-side (never served as uploaded).
11. **Tests:** Rust domain logic unit-tested; every endpoint has an integration test against a real Postgres (testcontainers or `sqlx::test`); UI has Playwright smoke tests for each role's main flow.

## Definition of done (v1)

- A Farmer, Agent, Buyer and Admin can each complete their core flow on a real Android device.
- APK downloadable from the website, self-updates via the in-app prompt.
- Arabic RTL and French fully translated; light & dark themes.
- Agent can create a Crop with photos offline and it syncs later.
- Backups run nightly and a restore has been tested once.

## Sources

- Tauri v2 plugins (sql, deep-link, notification release notes): https://v2.tauri.app/release/sql/v2.3.0/ , https://v2.tauri.app/release/deep-link/all-versions/ , https://v2.tauri.app/release/notification/v2.3.2/
- FCM for Tauri mobile (community): https://github.com/yanqianglu/tauri-plugin-mobile-push
- utoipa-axum: https://docs.rs/utoipa-axum/
- Self-hosting Protomaps/PMTiles: https://supabase.com/blog/self-host-maps-storage-protomaps
