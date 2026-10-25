# 10 — App screens per role

Reference legacy screens in `legacy/src/pages/**` for content, but redesign with 09. Each screen: loading (skeleton), empty, error (retry), offline states.

## 10.1 Auth & onboarding
Splash (logo, < 300 ms) → Language pick (first run) → Phone → OTP (autofill, resend timer) → Role choice (three illustrated cards: Farmer / Agent / Buyer) → Name + Wilaya/Commune + "use my location" → role home. Optional "Continue with Google" on the phone screen.

## 10.2 Shared
- **Home feed** (role-aware): search bar, kind chips (Crops / Land / Equipment / Wanted), wilaya filter, cards grid, "near me" sort.
- **Listing detail**: image carousel (swipe, pinch-zoom), YouTube lite, price, location mini-map, details per kind, owner/agent card with rating, primary CTA by kind (Pre-order / Request inspection / Inquire), share button (deep link `https://<domain>/l/{id}` → opens app via App Links, else website page with download CTA).
- **Create/Edit listing** wizard: kind → intent → details → photos → video links → location (map pin) → price → review → submit (shows "pending approval").
- **Requests** (incoming/outgoing tabs) with status pills, accept/reject, ContactActions after accept, mark completed, leave review.
- **Notifications inbox**, **Profile** (edit, language, theme, logout, delete account), **Videos** tab (channel feed), **Knowledge** (tips by topic), **AI assistant** (07), **About / privacy / support** (phone button like legacy).

## 10.3 Farmer
Home: my crops with stage progress, pending requests count, my Agent card (or "Find an agent near you" → map/list of nearby Agents → request Mandate with optional commission %), end Mandate.

## 10.4 Agent
Home: my Farmers list (search), "Add farmer" (name, phone, wilaya), Mandate requests to accept, quick action "New crop for farmer" (works offline, 12), my listings by status, incoming requests across all my farmers.

## 10.5 Buyer
Home: marketplace feed + map toggle (11), saved searches/favorites (local), my requests, post Wanted listing ("I want 2 tons of potatoes in Mascara").

## 10.6 Admin (in the same app, hidden unless `is_admin`; also usable on the website? no — app only in v1)
Moderation queue with swipe approve/reject + reason templates, users (search, block, verify agent), catalogs editor, stats dashboard (simple cards + sparkline), releases upload (15).

**Acceptance:** Playwright (web build) flows: farmer requests mandate → agent accepts; agent creates crop → admin approves → buyer pre-orders → farmer accepts → both see contact → complete → review. Runs in CI against the dev API with seeded data.
