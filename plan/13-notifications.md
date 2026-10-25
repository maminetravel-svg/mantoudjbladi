# 13 — Notifications: FCM push + in-app inbox

## 13.1 Events → notifications
Domain emits events in the same DB transaction into `notifications` (outbox pattern): `listing_approved`, `listing_rejected`, `pre_order_received`, `pre_order_accepted|rejected`, `inspection_requested|accepted|rejected`, `inquiry_received|accepted`, `mandate_requested|accepted|declined|ended`, `review_received`, `app_update_available` (broadcast).
Payload stores i18n key + params, not text → rendered in the user's locale at push time and in-app.

## 13.2 Dispatcher (`jobs` crate)
- Polls/LISTENs (`pg_notify`) for new rows, sends via **FCM HTTP v1 API** (`https://fcm.googleapis.com/v1/projects/{id}/messages:send`) with an OAuth token from the service account (`gcp_auth` or `yup-oauth2` crate). `PushSender` trait → `FcmPush`, later `ApnsPush` (or FCM for iOS too), `FakePush`.
- Message: `notification{title, body}` localized + `data{type, entity_id, deep_link}`; Android channel IDs: `requests` (high), `moderation`, `general`.
- Remove invalid tokens on `UNREGISTERED` errors. Collapse duplicates within 1 min.
- User prefs: per-channel toggles in Profile (`notification_prefs jsonb`).

## 13.3 App side
- Plugin: evaluate `tauri-plugin-mobile-push` (FCM/APNs, token refresh, tap handling) — https://github.com/yanqianglu/tauri-plugin-mobile-push . If unmaintained/unsuitable, write a minimal in-repo Kotlin plugin: `FirebaseMessagingService` + `getToken()` + emit events to JS. Keep the interface identical so swapping is trivial.
- `google-services.json` for the new Firebase project in `src-tauri/gen/android/app/` (gitignored? It's not secret but keep per-env); Android 13+ `POST_NOTIFICATIONS` runtime permission requested after the user's first meaningful action, not at launch.
- Register token: `POST /v1/devices` on login and on token refresh. Tap → navigate to `deep_link`.
- Inbox screen + unread badge on tab bar (polls `unread-count` on focus; push arrival invalidates query).

**Acceptance:** accepting a pre-order on device A produces a push on device B within 5 s, in B's language; tap opens the request; disabling the channel stops pushes but inbox still shows it.
