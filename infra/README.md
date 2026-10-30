# Infra

| File | What |
|---|---|
| `docker-compose.dev.yml` | Local PostGIS (`just db-up`) |
| `docker-compose.yml` | Production/staging: Caddy, api, Postgres+PostGIS, backup |
| `Caddyfile` | TLS, site, `api.`, `media.`, `tiles.` hosts, security headers |
| `backup/` | Nightly `pg_dump` + media → restic (14 daily / 8 weekly) |
| `scripts/provision.sh` | Harden a fresh VPS (SSH keys only, ufw 22/80/443, fail2ban, unattended-upgrades, Docker) |
| `scripts/update-tiles.sh` | Monthly Algeria PMTiles extract |
| `RESTORE.md` | Restore procedure and drill log |

## Fresh VPS in < 30 min

1. DNS: `A` records for `@`, `www`, `api`, `media`, `tiles` (and `staging`, `api.staging`, … if used) → VPS IP.
2. As root: `curl -fsSL https://raw.githubusercontent.com/OWNER/REPO/main/infra/scripts/provision.sh | bash` (or copy it over).
3. As `deploy`: `git clone` the repo to `/srv/mfb/repo`, then in `infra/`:
   - `cp .env.prod.example .env.prod` and `cp .env.api.example .env.api`; fill both (`openssl rand -hex 32` for secrets).
   - Put the Firebase service account at `/srv/mfb/secrets/fcm.json` (`chmod 600`).
   - `echo $GHCR_TOKEN | docker login ghcr.io -u OWNER --password-stdin`
4. `docker compose --env-file .env.prod up -d` — the API runs migrations on start.
5. Seed reference data once: `docker compose --env-file .env.prod run --rm --entrypoint /usr/local/bin/seed -e SEED_ADMIN_PHONE=+2135XXXXXXXX api`.
6. Tiles: install `pmtiles`, run `scripts/update-tiles.sh /srv/mfb/tiles`, add the monthly cron line from the script header.
7. Website: CI deploys `apps/web/build` to `/srv/mfb/site` (or `rsync` it once by hand).
8. Monitoring: add `https://api.$DOMAIN/readyz` and `https://$DOMAIN` to an uptime monitor (Uptime Kuma or a free external one).

## Staging

Same VPS, separate project: `docker compose -p mfb-staging --env-file .env.staging up -d` with `DOMAIN=staging.mantoudjbladi.dz`, its own `POSTGRES_PASSWORD`, `SITE_DIR`, and Caddy ports removed (route `*.staging` from the prod Caddy instead) — or a second small VPS, which is simpler.

## Kill switches

`app_config` rows toggle features without a deploy (read every minute):

```sql
INSERT INTO app_config (key, value) VALUES ('ai_enabled', 'false') ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value;
INSERT INTO app_config (key, value) VALUES ('registrations_enabled', 'false') ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value;
```

## Logs and errors

`docker compose logs -f api` (JSON lines).
