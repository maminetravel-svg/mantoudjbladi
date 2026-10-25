# Images on the VPS behind a MediaStore, R2 later

To keep costs at zero early on, images are re-encoded to AVIF/WebP variants and stored on the VPS disk, served by Caddy with immutable caching. All access goes through a `MediaStore` trait with an S3 implementation tested against MinIO, so moving to Cloudflare R2 + CDN is a config change with the same public hostname.
