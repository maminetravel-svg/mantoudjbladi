# 15 — Release, operations, CI

## 15.1 Docker & VPS
- `server/Dockerfile`: multi-stage with `cargo-chef` for cached deps, `SQLX_OFFLINE=true`, final image `gcr.io/distroless/cc-debian12` (or `debian:bookworm-slim` if libvips is used), non-root user. Target image < 60 MB.
- `infra/docker-compose.yml`: `caddy` (ports 80/443, volumes: site, media, tiles, apk, caddy_data), `api` (healthcheck `/readyz`, `restart: unless-stopped`, memory limit), `postgres` (postgis image, volume, tuned `shared_buffers` for VPS RAM), `backup`.
- `infra/Caddyfile`: `api.<domain>` → reverse_proxy api:8080; `<domain>` → static website + `/apk/*`; `media.<domain>` → file_server with immutable cache; `tiles.<domain>` → file_server with CORS; security headers (HSTS, CSP for the website), `encode zstd br gzip`.
- Replace legacy nginx/pm2/deploy.sh. Firewall: only 22/80/443; SSH key-only; fail2ban; unattended-upgrades.
- Migrations run on api startup (`sqlx::migrate!()`) guarded by advisory lock.

## 15.2 Backups & monitoring
- Nightly `pg_dump -Fc` + media `restic` snapshot to off-site storage (e.g. Backblaze B2 or R2), 14 daily/8 weekly retention; quarterly restore drill documented in `infra/RESTORE.md`.
- Uptime check (e.g. Uptime Kuma container or external free monitor) on `/readyz` and the website.
- Logs: JSON to stdout → `docker logs`; optional Grafana Loki later. Error tracking: Sentry (Rust `sentry` crate + `@sentry/svelte`) or self-hosted GlitchTip.

## 15.3 CI (GitHub Actions)
Jobs on PR: `rust` (fmt, clippy, nextest with postgis service), `api-contract` (gen-api diff), `web` (lint, typecheck `svelte-check`, unit tests vitest, build, size-limit, Lighthouse CI for website), `e2e` (Playwright against docker-compose stack). On tag `v*`: build & push api image to GHCR, deploy via SSH (`docker compose pull && up -d`), build signed APK.

## 15.4 Android build & signing
- Release keystore generated once, stored **only** in GitHub secrets (base64) + offline backup; never in repo. Debug keystore may stay committed (legacy commit `29616a9`) to keep a stable debug SHA-1 for Google sign-in — document in ADR.
- `pnpm tauri android build --apk --target aarch64 armv7` → sign with `apksigner` (v2+v3 schemes) → SHA-256.
- Version: `versionCode` = monotonically increasing integer from CI run number or tag; `versionName` = semver.
- Upload: CI calls `POST /v1/admin/releases` (multipart, admin service token) which stores APK under `/apk/` and inserts `app_releases`.
- Later for Play Store: `--aab` build, Play App Signing, `targetSdk` per Play policy.

## 15.5 In-app updates (sideloaded APK)
- `GET /v1/app/version?platform=android&code=123` → `{latest_code, latest_name, min_supported_code, apk_url, sha256, notes}`.
- On start (and daily): if `latest > current` → dismissible "Update available" sheet with notes; if `current < min_supported` → blocking screen.
- Download via Tauri (Rust `reqwest` streaming to cache dir with progress), verify SHA-256, then open the installer: needs a small Kotlin plugin using `FileProvider` + `ACTION_VIEW` with `application/vnd.android.package-archive` and the `REQUEST_INSTALL_PACKAGES` permission (prompt user to allow "install unknown apps" for this app). Must be disabled automatically in Play Store builds (build flag `DISTRIBUTION=playstore`) — Play policy forbids self-updating.

## 15.6 Environments
`dev` (local compose), `staging` (same VPS, separate compose project + DB + subdomain `staging.`), `prod`. Feature flags via `config` table for kill-switches (AI on/off, registrations on/off).

**Acceptance:** fresh VPS provisioned from `infra/README.md` in < 30 min; tag push results in deployed API + APK downloadable from website + older app shows update prompt; restore drill succeeds.
