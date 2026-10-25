# 03 — Backend core (Rust, axum)

Goal: a production-grade skeleton every feature plugs into.

## 3.1 Crates and dependencies
`api`: axum 0.8, tokio (full), tower-http (trace, cors, compression-full, timeout, request-id, limit), tower_governor (rate limiting), serde, utoipa + utoipa-axum + utoipa-scalar, tracing + tracing-subscriber (JSON in prod), figment or `config` for settings, thiserror, anyhow (bin only), uuid (v7), time, validator.
`db`: sqlx (postgres, runtime-tokio, tls-rustls, uuid, time, json, macros, migrate), geozero or sqlx PostGIS via `ST_AsGeoJSON`/raw lat/lng columns.
`domain`: no IO deps — pure structs, enums, state machines, permission checks.

## 3.2 App structure
```
api/src/
  main.rs          # load config, init tracing, build state, serve with graceful shutdown
  state.rs         # AppState { db: PgPool, media: Arc<dyn MediaStore>, sms, ai, push, cfg }
  error.rs         # ApiError -> problem+json (code, title, status, detail, fields)
  extract/         # AuthUser, AdminUser, Pagination, Locale (from Accept-Language)
  routes/          # one module per resource, each returns OpenApiRouter<AppState>
  openapi.rs       # merges routers, emits /openapi.json; Scalar UI at /docs only when cfg.dev
```
- Routes mounted under `/v1`.
- Health: `GET /healthz` (liveness), `GET /readyz` (DB ping).
- Config via env (`APP_ENV`, `DATABASE_URL`, `JWT_SECRET`, `PUBLIC_MEDIA_BASE_URL`, `SMS_PROVIDER`, `AI_PROVIDER`, `FCM_SERVICE_ACCOUNT_JSON`, ...). Fail fast on missing values.

## 3.3 Cross-cutting middleware
- Request ID + structured tracing span per request (method, route, status, latency, user_id).
- CORS: allow `tauri://localhost`, `http://tauri.localhost`, `https://tauri.localhost` (Android uses the latter), the website origin, and `localhost:5173` in dev.
- Compression (br/zstd/gzip), 15 s timeout, body limit 1 MB except upload routes (15 MB).
- Rate limiting with tower_governor: **on in every env except `APP_ENV=test`** (fixes legacy commit `d46ae32` which disabled it in dev); tight limits on `/v1/auth/*` (5/min/IP + 5/hour/phone).
- `ETag`/`Cache-Control` on public GET lists (short max-age 30 s, `stale-while-revalidate`).

## 3.4 OpenAPI → TypeScript
- `cargo run -p api -- --print-openapi > packages/api-client/openapi.json`.
- `bun run --filter api-client gen` runs `openapi-typescript` → `schema.d.ts`; client is `openapi-fetch` typed with it.
- `just gen-api` does both; CI job `api-contract` runs it and `git diff --exit-code`.

## 3.5 Testing harness
- `#[sqlx::test]` per integration test (fresh DB per test, migrations applied).
- `tests/common/mod.rs`: `TestApp` that builds the router with fake adapters (FakeSms records codes, FakeAi echoes, FakePush records).
- `cargo nextest` in CI.

**Acceptance:** `GET /healthz` 200; `GET /openapi.json` valid (validate with `@redocly/cli lint`); a deliberately invalid request returns problem+json with `code: "validation_failed"` and per-field errors; p95 of `/healthz` under `oha -z 10s` < 2 ms locally.
