# 12 — Offline: Agent create/edit queue + read cache

Scope (decided): Agents can create and edit Farmers and Listings (with photos) offline; everyone can browse cached data read-only.

## 12.1 Local database (`tauri-plugin-sql`, SQLite)
Migrations in `src-tauri/migrations/`:
- `outbox(id TEXT PK /* = client_ref uuid */, op TEXT /* create_listing|update_listing|create_farmer|upload_image */, payload JSON, depends_on TEXT NULL, status TEXT /* queued|sending|failed|done */, attempts INT, last_error TEXT, created_at)`.
- `local_media(id, file_path, status, server_media_id NULL)` — photos saved to app data dir (`appDataDir()`), compressed (06.3) first.
- `query_cache(key TEXT PK, data JSON, updated_at)` — persisted TanStack Query cache (lists, details, my data).

## 12.2 Sync engine (`src/lib/sync/`)
1. Triggers: app start, network regained (`navigator.onLine` + periodic ping to `/healthz`), user pull-to-refresh, every 2 min while foreground.
2. Process outbox in order respecting `depends_on` (upload images → create listing that references them; create farmer → listing for that farmer). Map local IDs → server IDs in a `id_map` table and rewrite payloads before sending.
3. **Idempotency:** every create carries `client_ref`; server returns existing record on retry (05.4). Exponential backoff (5 s → 10 min), stop after 10 attempts → show in "Needs attention" list.
4. Conflicts on edit: send `If-Match: <updated_at/etag>`; server returns `412` if changed → UI shows both versions, agent chooses (last-write-wins is acceptable fallback for v1 with a toast).
5. UI: a sync badge in the top bar (`3 pending`), per-item status chips ("waiting for network"), drafts visible immediately in "My listings" with a cloud-off icon.

## 12.3 Read cache
- Persist query cache to SQLite after successful fetches (throttled); hydrate on start → instant UI, then revalidate.
- Images: rely on HTTP cache of the webview; additionally prefetch `thumb` variants of cached lists.
- Size cap 50 MB; LRU eviction.

## 12.4 Background sync
Android WorkManager via a small Kotlin plugin is optional (v1.1). v1 syncs when the app is open.

**Acceptance:** airplane-mode test on device: create farmer + crop with 3 photos → kill app → reopen → re-enable network → all synced exactly once (no duplicates, verified in DB); edit conflict shows the 412 flow; cold start offline shows cached feed.
