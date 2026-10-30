#!/bin/sh
# Nightly: pg_dump (custom format) + media → restic (off-site, encrypted).
# Retention: 14 daily, 8 weekly (plan 15.2).
set -eu
restic snapshots >/dev/null 2>&1 || restic init
dump=/tmp/mfb-$(date -u +%Y%m%dT%H%M%SZ).dump
pg_dump -Fc -f "$dump"
restic backup --tag db "$dump"
rm -f "$dump"
restic backup --tag media /srv/media
restic forget --prune --keep-daily 14 --keep-weekly 8
restic check --read-data-subset=1%
echo "backup ok $(date -u)"
