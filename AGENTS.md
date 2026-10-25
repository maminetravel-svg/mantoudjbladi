# Agent rules for Mantoudj Bladi

Read before any change: `GLOSSARY.md`, `docs/adr/*`, `plan/00-overview.md`, and the phase file for your task.

## Layout
- `apps/mobile` — Tauri v2 + SvelteKit app (Android first)
- `apps/web` — prerendered landing site
- `packages/ui`, `packages/i18n`, `packages/api-client` (generated — never hand-edit)
- `server/` — Rust Cargo workspace (`crates/api|domain|db|media|adapters|jobs`), `server/migrations/`
- `infra/` — compose files, Caddyfile, scripts
- `legacy/` — old React/Capacitor/Express code. Read-only reference; do not modify or import.

## Commands
- `just db-up` — local PostGIS on :5432 (user/pass/db `mfb`)
- `just fmt`, `just lint`, `just test` — must pass before you finish
- `just gen-api` — regenerate OpenAPI + TS client after any handler change

## Rules
- Use glossary terms exactly (Listing, Offer, Wanted, Mandate, PreOrder, InspectionRequest, Wilaya, Commune).
- Every user-visible string goes through i18n (`ar` default RTL, `fr`).
- CSS: logical properties only (`ms-`, `pe-`, `start-`), never `ml-`/`pr-`/`left-`.
- Money is integer DZD centimes; IDs are UUIDv7; times are UTC `timestamptz`.
- Errors are RFC 9457 problem+json with a stable `code`.
- No secrets in git. `.env.example` only. Never commit release keystores.
- Do one plan task at a time; meet its acceptance criteria; report what you ran.
