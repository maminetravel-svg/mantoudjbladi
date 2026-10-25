# Mantoudj Bladi — Rebuild Plan

This folder is the complete, step-by-step plan to rebuild Mantoudj Bladi as a fast, beautiful
Tauri v2 mobile app (Android first, iOS later) with a Rust backend and a marketing website.
**Nothing here has been executed.** Each phase is a self-contained file you can hand to an AI coding agent.

## How to use this plan with an AI agent

1. Give the agent `00-overview.md`, `/GLOSSARY.md`, `/docs/adr/*` and **one** phase file.
2. Tell it: "Implement task X.Y only. Meet every acceptance criterion. Run the listed checks. Stop and report."
3. Review, commit, move to the next task. Never run two phases in parallel unless the file says they're independent.
4. Each task lists **Depends on**, **Steps**, **Acceptance criteria**, and **Checks** (commands that must pass).

## Phase order

| # | File | What | Depends on |
|---|------|------|-----------|
| 0 | [00-overview.md](00-overview.md) | Architecture, stack, conventions | — |
| 1 | [01-repo-setup.md](01-repo-setup.md) | New monorepo layout, archive the old code, tooling | 0 |
| 2 | [02-database.md](02-database.md) | PostgreSQL + PostGIS schema, migrations, seed | 1 |
| 3 | [03-backend-core.md](03-backend-core.md) | Rust axum skeleton, errors, config, OpenAPI | 2 |
| 4 | [04-auth.md](04-auth.md) | Phone OTP, Google sign-in, sessions, roles | 3 |
| 5 | [05-domain-api.md](05-domain-api.md) | Farmers, Agents, Mandates, Listings, Requests, Admin | 4 |
| 6 | [06-media.md](06-media.md) | Image pipeline on VPS (AVIF/WebP), R2-ready storage, YouTube | 3 |
| 7 | [07-ai.md](07-ai.md) | Provider-agnostic AI endpoint | 4 |
| 8 | [08-frontend-foundation.md](08-frontend-foundation.md) | Tauri v2 + SvelteKit + Tailwind v4 + i18n/RTL + API client | 3 |
| 9 | [09-design-system.md](09-design-system.md) | Tokens, components, motion, light/dark | 8 |
| 10 | [10-app-screens.md](10-app-screens.md) | Every screen per role | 5, 9 |
| 11 | [11-maps.md](11-maps.md) | MapLibre + self-hosted Protomaps Algeria | 10 |
| 12 | [12-offline.md](12-offline.md) | SQLite queue + sync for Agents, read cache | 10 |
| 13 | [13-notifications.md](13-notifications.md) | FCM push + in-app inbox | 5, 10 |
| 14 | [14-website.md](14-website.md) | Landing site: APK download, privacy, SEO | 9 |
| 15 | [15-release-and-ops.md](15-release-and-ops.md) | Docker, VPS, CI, APK signing, in-app updates, backups, monitoring | all |
| 16 | [16-ios-later.md](16-ios-later.md) | What to do when iOS starts | 15 |
| 17 | [17-improvements-backlog.md](17-improvements-backlog.md) | Researched v2 ideas across all areas | — |

## Decisions already made (do not re-litigate)

See `/docs/adr/`. Summary: no existing users → clean rebuild; REST + OpenAPI (not gRPC/GraphQL);
PostgreSQL + PostGIS; Svelte 5 + SvelteKit static + Tailwind v4; Arabic RTL default + French;
images on VPS now, R2+CDN later; videos are YouTube links; phone OTP primary + Google optional;
MapLibre + Protomaps; offline Agent editing; FCM push; no chat, no payments in v1.
