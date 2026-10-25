# 06 — Media: images on the VPS (R2-ready), videos on YouTube

## 6.1 MediaStore abstraction
```rust
#[async_trait] pub trait MediaStore: Send + Sync {
    async fn put(&self, key: &str, bytes: Bytes, content_type: &str) -> Result<()>;
    async fn delete(&self, key: &str) -> Result<()>;
    fn public_url(&self, key: &str) -> String;   // PUBLIC_MEDIA_BASE_URL + key
}
```
- `LocalDiskStore { root: /var/lib/mfb/media }` — served by Caddy at `https://media.<domain>/` with `Cache-Control: public, max-age=31536000, immutable`.
- `S3Store` (via `aws-sdk-s3` or `object_store` crate) — works with **Cloudflare R2** by setting the endpoint. Implement it now behind a feature flag and test it against MinIO in CI, so the switch later is config-only.
- Keys are content-addressed: `img/{sha256[0..2]}/{sha256}/{variant}.{ext}` → dedupe + immutable caching.

## 6.2 Upload flow
1. `POST /v1/media/images` multipart (one file, ≤ 15 MB, `image/jpeg|png|webp|heic`).
2. Server validates magic bytes (`infer` crate), **strips EXIF/GPS** (privacy), auto-orients, rejects > 40 MP.
3. Processing on `spawn_blocking` (bounded by a `Semaphore` = CPU cores) generates variants:
   | variant | longest edge | formats |
   |---|---|---|
   | `thumb` | 320 px | AVIF q≈50, WebP q≈75 |
   | `card` | 720 px | AVIF, WebP |
   | `full` | 1600 px | AVIF, WebP |
   No original is kept (saves space; 1600 px is plenty for phones). Optional env `KEEP_ORIGINAL=false`.
4. Compute **BlurHash** (or ThumbHash) for instant placeholders; store width/height to avoid layout shift.
5. Returns `{id, variants:{thumb:{avif,webp},…}, width, height, blurhash}`.
- Library choice: prefer `libvips` (via `libvips` crate or calling `vips` CLI) — fastest and lowest memory; fallback pure-Rust `image` + `fast_image_resize` + `ravif` + `webp`. Benchmark both on a 12 MP phone photo; pick the one < 1.5 s and < 200 MB RSS on the VPS.
- Expected size: ~25–60 KB per `card` AVIF vs ~3–5 MB phone JPEG → ~98% saving with no visible loss at display size.

## 6.3 Client-side pre-compression
Before upload, the app resizes to 2048 px and JPEG q 0.85 in a Web Worker (`OffscreenCanvas`) — cuts upload time on 3G and server CPU. Upload with progress + retry; offline uploads go through the queue (12).

## 6.4 Serving in the UI
`<Picture>` component: `<picture><source type="image/avif" srcset><source type="image/webp" srcset><img loading="lazy" decoding="async" width height style="background: blurhash"></picture>`, with `sizes` set per layout.

## 6.5 Garbage collection
Daily job: delete media not referenced by any listing/user/catalog and older than 24 h.

## 6.6 YouTube videos
- Listing form accepts YouTube URLs (`youtube.com/watch?v=`, `youtu.be/`, `/shorts/`); server extracts and validates the 11-char ID with regex, optionally checks existence via oEmbed `https://www.youtube.com/oembed?url=…` (no API key needed) and stores the title.
- Policy (ADR 0006): videos are uploaded by the team to the official channel; agents paste the link. Admin approval covers the link.
- UI: **lite embed** — show the thumbnail `https://i.ytimg.com/vi/{id}/hqdefault.jpg` with a play button; load `https://www.youtube-nocookie.com/embed/{id}` iframe only on tap (saves ~500 KB+ per page). On Android, an "Open in YouTube" button uses the `vnd.youtube:` intent via `tauri-plugin-opener`.
- A "Videos" tab in the app lists the channel's latest videos via the channel RSS feed `https://www.youtube.com/feeds/videos.xml?channel_id=…`, fetched and cached server-side every hour (`GET /v1/videos`) — no API quota.

## 6.7 Migration to R2 + CDN (when scaling) — runbook only
1. Create R2 bucket + custom domain `media.<domain>` behind Cloudflare.
2. `rclone sync /var/lib/mfb/media r2:mfb-media`.
3. Set `MEDIA_STORE=s3`, `S3_ENDPOINT`, keys; `PUBLIC_MEDIA_BASE_URL` unchanged (same hostname) → zero client changes.
4. Optional: Cloudflare Images/transform later.

**Acceptance:** uploading a 12 MP JPEG yields 6 files totalling < 400 KB, EXIF removed (verify with `exiftool`), served with immutable cache headers; MinIO test for S3Store passes; YouTube ID parser unit-tested with 10 URL shapes.

## Implementation notes (as built)
- No libvips on the build machine, so the pure-Rust path is used: `image` + `fast_image_resize` + `ravif` + `webp`. Measured on a 12 MP JPEG without rav1e assembly: 0.76 s, 186 MB peak RSS, 165 KB for all six files. Install `nasm` in the Docker build and enable `media/asm` for roughly 2-3x faster AVIF.
- HEIC is rejected with `415 unsupported_format`; the app converts to JPEG before upload (6.3).
- MinIO no longer publishes public images, so the S3 store is tested against `adobe/s3mock` (`S3_TEST_ENDPOINT=http://localhost:9010 cargo test -p media --features s3`).
- Uploads have their own 120 s timeout; every other route keeps 15 s.
