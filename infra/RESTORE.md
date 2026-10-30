# Restore

Backups: restic repository `$RESTIC_REPOSITORY`, tags `db` (pg_dump custom format) and `media`.

## Database

```sh
cd /srv/mfb/repo/infra
docker compose --env-file .env.prod exec backup restic snapshots --tag db
docker compose --env-file .env.prod exec backup sh -c '
  restic restore latest --tag db --target /tmp/r &&
  f=$(find /tmp/r -name "*.dump" | head -1) &&
  pg_restore --clean --if-exists --no-owner -d mfb "$f"'
docker compose --env-file .env.prod restart api
```

To test without touching production, restore into a scratch DB instead: `createdb mfb_drill` then `pg_restore -d mfb_drill`, and compare `SELECT count(*) FROM listings`.

## Media

```sh
docker compose --env-file .env.prod run --rm -v mfb_media:/restore backup \
  restic restore latest --tag media --target /restore --include /srv/media
```

(The files land under `/restore/srv/media`; move them to the volume root.)

## Drill log (quarterly)

| Date | Who | Snapshot | Result | Duration |
|---|---|---|---|---|
| | | | | |
