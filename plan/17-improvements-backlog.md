# 17 — Improvement backlog (researched ideas, post-v1)

Ranked by value / effort. Each item is a candidate for a future phase file.

## Product
1. **Market price board** — daily wholesale prices per crop/wilaya (scraped/entered by admins or agents), trend sparkline; huge value for farmers negotiating Pre-orders.
2. **Weather & farming calendar** — per-commune forecast (Open-Meteo, free, no key) + planting/irrigation tips per crop stage; push alerts for frost/heatwave/sirocco.
3. **Saved searches with alerts** — Buyer saves "tomatoes, Biskra, ≥ 1 t" → push when a matching listing is approved.
4. **Wanted ↔ Offer matching** — auto-suggest matching offers to Wanted posters and vice versa (SQL similarity on kind/type/wilaya/price).
5. **Land plot polygons & area calc** on the map, with satellite layer.
6. **Agent verification & trust** — ID check badge, response-time metric, completed-deal count, reviews already in v1.
7. **Voice input** for listing descriptions and AI questions (Arabic/Darija speech-to-text) — low-literacy friendly.
8. **Crop disease detection** from a photo via the AI provider's vision model.
9. **Transport / logistics** partners listing (trucks, cold storage) — new listing kind.
10. **In-app chat** (deliberately excluded in v1) — revisit if WhatsApp handoff causes drop-off; measure first.
11. **Payments/escrow** (CIB / Edahabia via SATIM, or BaridiMob) — only when deals move on-platform; regulatory work required.
12. **Tamazight (Kabyle) locale** — i18n already supports adding a language.
13. **Web marketplace** (read-only browsing on the website with SEO pages per wilaya/crop) — strong organic growth channel; the API is already public-read.

## Engineering
1. **Offline map extracts per wilaya** (11.4) and **background sync** with WorkManager (12.4).
2. **Move media to R2 + Cloudflare CDN** (runbook in 06.7) when bandwidth > ~1 TB/month or VPS disk > 70%.
3. **Read replicas / PgBouncer** only when needed; current single Postgres handles far beyond expected load.
4. **Meilisearch** if Postgres FTS quality for Arabic proves insufficient (stemming, typo tolerance).
5. **OpenTelemetry tracing** → Grafana Tempo; RUM for app performance (Sentry performance).
6. **Feature flag service** & A/B for onboarding conversion.
7. **Play Store & App Store submission** checklists (data safety form, content rating, target SDK).
8. **Accessibility audit** with real older farmers; large-text mode.
9. **Analytics**, privacy-friendly (self-hosted Plausible/Umami for website; PostHog self-hosted or simple event table for app funnels).

## Growth
- Referral by Agents (agent invites farmers via WhatsApp deep link with their code → auto Mandate request).
- YouTube channel playlist per crop type, linked contextually on crop detail pages.
- QR code posters for souks/cooperatives pointing to `/download`.
