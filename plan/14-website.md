# 14 — Website (landing only)

Scope (decided): marketing site with APK download + privacy policy; no web marketplace in v1. `apps/web`, SvelteKit with `adapter-static` and **full prerender**, sharing `packages/ui` and `packages/i18n`.

## 14.1 Pages (each in `/ar/` (default, RTL) and `/fr/`, `hreflang` alternates)
- **Home**: hero (headline, short value prop for Farmers / Agents / Buyers, phone mockup with real screenshots, big "Download for Android" button + "iOS coming soon" badge, file size + version + "safe to install" note), how-it-works (3 steps), features grid, map of Algeria with listing counts per wilaya (static numbers fetched at build time from `/v1/admin/stats` public subset or `/v1/stats/public`), testimonials placeholder, video section (latest 3 channel videos via the cached `/v1/videos`, lite embeds), FAQ (incl. "how to install an APK" with screenshots), footer with support phone & WhatsApp.
- **Download** `/download`: auto-detect Android; button to latest signed APK `https://<domain>/apk/mantoudj-bladi-<version>.apk` (+ SHA-256 shown), step-by-step "allow install from unknown sources" guide, QR code for desktop visitors.
- **Privacy policy** `/privacy` (port from legacy commit `5965f28`, update for: phone, location, photos, FCM, AI provider, data deletion), **Terms** `/terms`, **Delete account** `/delete-account` (Play Store requirement: explains in-app deletion + a request form via phone/email).
- **Listing share page** `/l/{id}` — a tiny client-rendered page (or Caddy rewrite to a prerendered shell) that shows the listing preview from the API and "Open in app / Download"; also serves Android **App Links** (`/.well-known/assetlinks.json`).

## 14.2 Look
Earthy hero with full-bleed photography of Algerian fields (own photos or licensed; optimized AVIF via the same pipeline, `fetchpriority=high` on the hero), subtle scroll-driven animations (CSS `animation-timeline: view()` with fallback), light/dark.

## 14.3 SEO & performance
- Lighthouse ≥ 95 in all categories on mobile; total JS on home ≤ 30 KB (most pages need zero JS — use `csr = false` where possible).
- Meta/OG/Twitter cards per page and per language, OG image generated at build (`@vercel/og`-like via `satori` + `resvg`).
- `sitemap.xml`, `robots.txt`, JSON-LD (`MobileApplication`, `Organization`, `FAQPage`).
- Deployed as static files served by Caddy with `immutable` caching for hashed assets.

**Acceptance:** Lighthouse CI budget passes; APK link always points to latest release (generated from `app_releases` at deploy, or `/apk/latest` redirect handled by the API); assetlinks verified with `adb shell pm verify-app-links`.
