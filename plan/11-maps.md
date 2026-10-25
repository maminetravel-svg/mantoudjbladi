# 11 — Maps: MapLibre GL + self-hosted Protomaps (Algeria)

## 11.1 Tiles
1. Install `pmtiles` CLI (go-pmtiles release binary).
2. Extract Algeria (bbox ≈ `-8.7,18.9,12.0,37.2`, or better a GeoJSON border for `--region`) from the latest daily build listed at https://maps.protomaps.com/builds: `pmtiles extract https://build.protomaps.com/<YYYYMMDD>.pmtiles algeria.pmtiles --region=algeria.geojson --maxzoom=15`.
3. Expect a few hundred MB at z15; measure. If too large, use `--maxzoom=14` (still street-level enough for farms).
4. Serve from Caddy at `https://tiles.<domain>/algeria.pmtiles` — **HTTP Range requests** required (Caddy `file_server` supports them), CORS for app origins, long cache.
5. Monthly refresh script in `infra/scripts/update-tiles.sh` (cron).
6. Satellite imagery is useful for land plots: optional raster layer from a free source with compatible license (e.g. Esri World Imagery has usage terms — check; or Sentinel-2 cloudless by EOX, CC-BY-NC-SA for non-commercial — verify licence before use). Mark as v2 if licensing unclear.

## 11.2 Style
- Use `@protomaps/basemaps` to generate a style, then recolor with design tokens (light + dark variants); labels: Arabic first with Latin fallback (`name:ar`, `name`), font glyphs self-hosted (`/fonts/{fontstack}/{range}.pbf`) — include Noto Sans Arabic glyphs.
- RTL text: load `@mapbox/mapbox-gl-rtl-text` plugin via `maplibregl.setRTLTextPlugin` (needed for Arabic shaping).

## 11.3 Components
- `MapView.svelte` (lazy-imported): props `center`, `zoom`, `markers | geojsonUrl`, `onSelect`; uses `pmtiles` protocol (`maplibregl.addProtocol('pmtiles', new Protocol().tile)`).
- Clustering via GeoJSON source `cluster: true`; custom marker colors per kind (crop/land/equipment); tap → bottom sheet preview card.
- `LocationPicker.svelte`: draggable pin + "use my location" (`tauri-plugin-geolocation`, ask permission with rationale screen); reverse-lookup commune via `GET /v1/geo/locate?lat&lng` (PostGIS nearest commune centroid).
- Land listings: optional polygon drawing for the plot boundary (v2 — note in backlog).

## 11.4 Offline maps (stretch)
Cache tile ranges viewed recently via Service Worker? Not available in Tauri the same way — instead allow downloading a wilaya-sized `.pmtiles` extract (pre-cut per wilaya on the server) to app storage and point the protocol at a local file. Mark v1.1.

**Acceptance:** map renders Arabic labels correctly shaped; 2,000 clustered markers pan at 60 fps on mid-range device; tile file served with `206 Partial Content`.

Sources: https://supabase.com/blog/self-host-maps-storage-protomaps , https://snorpey.codes/en/articles/selfhosted-openstreetmaps-widgets-with-protomaps , https://maplibre.org/flutter-maplibre-gl/advanced/pmtiles/
