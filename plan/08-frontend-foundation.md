# 08 — Frontend foundation: Tauri v2 + SvelteKit + Tailwind v4

## 8.1 Scaffold `apps/mobile`
1. `pnpm create svelte` (SvelteKit, TypeScript, Svelte 5) → `@sveltejs/adapter-static` with `fallback: 'index.html'`; in `src/routes/+layout.ts`: `export const ssr = false; export const prerender = false;`.
2. `pnpm tauri init` then `pnpm tauri android init`. `tauri.conf.json`: `identifier: "dz.mantoudjbladi.app"` (decide final ID now — it can't change after Play Store release), `devUrl: http://localhost:5173`, `frontendDist: ../build`.
3. Vite: `server.host` = `TAURI_DEV_HOST` for device dev (`pnpm tauri android dev`).
4. Android: `minSdk 24`, target latest; enable R8 minify; ABI splits (arm64-v8a, armeabi-v7a) to shrink APK; the universal APK is offered as fallback.
5. Capabilities (`src-tauri/capabilities/default.json`): grant only the permissions of the plugins below (least privilege). API calls use plain `fetch` from the webview with CORS — no `http` plugin.
6. Plugins: `tauri-plugin-sql` (sqlite), `tauri-plugin-geolocation`, `tauri-plugin-opener`, `tauri-plugin-deep-link`, `tauri-plugin-os`, `tauri-plugin-store`, `tauri-plugin-haptics`, push (13).

## 8.2 Tailwind v4
`@tailwindcss/vite`; `src/app.css` imports `packages/ui/theme.css` (tokens from 09). No `tailwind.config.js` needed.

## 8.3 i18n + RTL
- **Paraglide JS** (inlang) with messages in `packages/i18n/messages/{ar,fr}.json`; type-safe `m.listing_create_title()`.
- `<html lang dir>` set from locale (`ar` → `rtl`). Locale persisted in `tauri-plugin-store`, default from device (`tauri-plugin-os` locale) → `ar` fallback.
- Numbers: Western digits by default in both locales (common in Algeria), configurable; `Intl.NumberFormat('ar-DZ'|'fr-DZ')` for DZD; dates via `Intl.DateTimeFormat`.
- Directional icons (arrows, chevrons) flip with `rtl:-scale-x-100`.
- Port all legacy Arabic strings from `legacy/src/**` into `ar.json` (script: grep Arabic ranges `[؀-ۿ]`, dedupe, assign keys); translate to French.

## 8.4 API client & data layer
- `packages/api-client`: `createClient<paths>({ baseUrl: PUBLIC_API_URL })` with middleware: attach access token, on 401 refresh once (single-flight), map problem+json `code` → i18n message.
- **TanStack Query (Svelte 5)**: query keys per resource, `staleTime` 30 s for lists, optimistic updates for accept/reject; persist cache to SQLite for offline reads (12).
- Global state with Svelte 5 runes in `.svelte.ts` modules (`session.svelte.ts`, `prefs.svelte.ts`) — no Zustand equivalent needed.

## 8.5 Routing & navigation
Route groups: `(auth)/login`, `(auth)/verify`, `(auth)/onboarding`, `(app)/…` with role-aware bottom tab bar. Guards in `+layout.ts` (`redirect` when no session or onboarding incomplete). Android back button handled via Tauri `onBackButtonPress` → `history.back()` / exit on root.

## 8.6 Performance setup
- View Transitions API for page transitions (`onNavigate` + `document.startViewTransition`), fallback none.
- Route-level code splitting (default in SvelteKit); MapLibre loaded via dynamic `import()` only on map routes (~250 KB).
- Fonts self-hosted, subset (Arabic + Latin), `font-display: swap`, preload the regular weight only.
- Budget check in CI: `vite build` + `size-limit` on `build/_app/immutable/entry/*`.

**Acceptance:** `pnpm tauri android dev` runs on an emulator and a real device; Arabic page renders RTL with correct font; login screen calls the real API; cold start to interactive < 1.5 s on a mid-range device (record with `adb shell am start -W`).
