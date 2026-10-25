# 09 — Design system ("earthy modern")

Goal: a stunning, consistent, accessible UI shared by the app and website (`packages/ui`).

## 9.1 Brand tokens
1. Extract palette from `packages/ui/assets/brand/logo_mfb.png` (e.g. `node-vibrant` or by eye) → primary green, accent (wheat/sand), earth brown.
2. Build scales 50–950 in **OKLCH** for each: `--color-leaf-*` (primary), `--color-wheat-*` (accent), `--color-soil-*` (neutral warm), plus semantic `success/warning/danger/info`.
3. Semantic tokens in `theme.css` via Tailwind v4 `@theme`: `--color-bg`, `--color-surface`, `--color-surface-raised`, `--color-text`, `--color-text-muted`, `--color-border`, `--color-primary`, `--color-on-primary`, `--color-accent`… Dark theme overrides under `[data-theme=dark]` and `prefers-color-scheme`.
4. Contrast: every text/background pair ≥ WCAG AA 4.5:1 (script check with `culori`).
5. Radius `--radius-sm 8 / md 14 / lg 22 / pill`; elevation via soft warm shadows; spacing on 4-px grid.

## 9.2 Typography
- **IBM Plex Sans Arabic** (400/500/600/700) for Arabic, **Inter** (variable) for Latin; stack: `"IBM Plex Sans Arabic", "Inter", system-ui`.
- Scale: 12/14/16/18/22/28/36; Arabic line-height 1.7, Latin 1.5. Body 16 px minimum (readability for older farmers).
- Self-host woff2 subsets in `packages/ui/fonts/`.

## 9.3 Motion
- Durations 120/200/320 ms, easing `cubic-bezier(.2,.8,.2,1)`; Svelte `transition:` presets (`fadeUp`, `scaleIn`), spring for bottom sheets.
- Respect `prefers-reduced-motion`.
- Micro-interactions: haptic tap on primary actions (`tauri-plugin-haptics`), pull-to-refresh, skeleton loaders with shimmer, success check animation after posting.

## 9.4 Components (Svelte 5, snippets, fully typed, RTL-safe)
Button (primary/secondary/ghost/danger, loading), IconButton, Input, Textarea, PhoneInput (+213 mask), OtpInput (6 boxes, autofill), Select/Combobox (Wilaya/Commune searchable), Chip/FilterChips, Card, ListingCard (cover with blurhash, price, location, stage badge), Badge, Avatar, RatingStars, Tabs, BottomTabBar, TopAppBar (large title collapsing), BottomSheet, Dialog, Toast, EmptyState (illustration), Skeleton, Picture (06), YouTubeLite (06), ImagePicker (camera/gallery, reorder, progress), PriceInput (DZD), Stepper (multi-step forms), MapView (11), StatusPill (pending/approved/rejected), ContactActions (Call / WhatsApp).
- Icons: **Lucide Svelte** (tree-shaken) + a few custom agriculture icons (SVG).
- Illustrations: a consistent set of empty-state illustrations (one style, brand colors).
- Accessibility: 48 px touch targets, focus rings, labels, `aria-live` toasts.

## 9.5 Showcase
`apps/mobile/src/routes/dev/ui` (only in dev) showing every component in light/dark × ar/fr — the acceptance surface for this phase. Optionally Storybook-free; Playwright screenshot tests of this page catch regressions.

**Acceptance:** showcase page complete; contrast script passes; screenshot tests for 4 combinations committed.
