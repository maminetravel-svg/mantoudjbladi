# 04 — Authentication & authorization

Goal: phone + OTP as the primary login, Google as optional, with secure token handling on mobile.

## 4.1 SMS adapter (provider-swappable)
```rust
#[async_trait] pub trait SmsSender: Send + Sync {
    async fn send(&self, to_e164: &str, text: &str) -> Result<(), SmsError>;
}
```
Implementations: `LocalGatewaySms` (HTTP call to the self-hosted gateway described in `docs/sms-gateway.md` — e.g. an Android phone running an SMS-gateway app, or a DZ provider's HTTP API), `TwilioSms` (fallback), `ConsoleSms` (dev: logs code), `FakeSms` (tests). Chosen via `SMS_PROVIDER`. Add a `FallbackSms(primary, secondary)` wrapper.
Message text localized: `"رمز التحقق لمنتوج بلادي: 123456"` / French variant; include app hash for Android SMS Retriever auto-fill (see 4.5).

## 4.2 OTP flow
- `POST /v1/auth/otp/request {phone}` → normalize to E.164 (`+213` + 9 digits; accept `05/06/07…`), create challenge: 6-digit code, **argon2/sha256-hmac hashed**, TTL 5 min, max 5 attempts, resend cooldown 60 s. Always respond 202 (no user enumeration).
- `POST /v1/auth/otp/verify {phone, code, device_id}` → if new phone: create user with `role = NULL` (onboarding pending) → returns tokens + `needs_onboarding`.
- `POST /v1/auth/onboarding {role, display_name, wilaya_code, commune_id, location?}` — role chosen once; changing role later is an admin action.

## 4.3 Google sign-in (optional, links to a phone)
- Mobile: native Google sign-in via Android Credential Manager. Tauri has no official plugin — evaluate a community plugin (`tauri-plugin-google-auth` or similar) or write a minimal Kotlin Tauri plugin (~100 lines) calling Credential Manager `GetGoogleIdOption`, returning the **ID token**.
- Server: `POST /v1/auth/google {id_token}` → verify signature against Google JWKS (cache keys), `aud` = web client ID, `iss`, `exp`. If `google_sub` linked → login; else return `needs_phone` and require OTP to link (every account must have a verified phone — the counter-party reveal depends on it).
- Remove legacy `@codetrix-studio/capacitor-google-auth`, passport, `@react-oauth/google`.

## 4.4 Tokens & sessions
- Access token: JWT (EdDSA/Ed25519 or HS256), 15 min, claims `sub, role, adm, ver`.
- Refresh token: opaque 256-bit random, stored **hashed**, 60-day sliding, **rotation with reuse detection** (reuse → revoke the whole family).
- `POST /v1/auth/refresh`, `POST /v1/auth/logout`, `GET /v1/me`, `PATCH /v1/me`, `DELETE /v1/me` (account deletion — required by Play Store policy; soft delete + purge job after 30 days).
- Mobile storage: refresh token in Android Keystore-backed storage (`tauri-plugin-stronghold` or a keystore-backed secure-storage plugin); access token in memory only.

## 4.5 Android OTP autofill
Use the SMS User Consent API or SMS Retriever (11-char app hash appended to SMS) via a tiny Kotlin plugin, so the code fills itself. Fallback: `autocomplete="one-time-code"` input.

## 4.6 Authorization
Domain function `can(actor, action, resource) -> bool` in `domain::policy`, unit-tested with a table of cases:
- Farmer (with login) edits own farmer_profile and own listings; Agent edits listings of Farmers with an **active Mandate** or farmer profiles they created and that have no login.
- Only owners/mandated agents accept/reject Pre-orders & Inspection Requests on a listing.
- Admin: moderation, block users, catalogs, releases. Super admin: manage admins.
- Blocked users: 403 on every write.

**Acceptance:** integration tests for: OTP happy path, wrong code ×5 locks, expired code, resend cooldown, refresh rotation + reuse detection, Google token with wrong `aud` rejected, policy table ≥ 30 cases green.
