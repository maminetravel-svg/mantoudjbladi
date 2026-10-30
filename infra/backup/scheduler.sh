#!/bin/sh
# Runs backup.sh once a day at BACKUP_HOUR_UTC (no cron daemon needed).
last=""
while true; do
  today=$(date -u +%F)
  hour=$(date -u +%H | sed 's/^0//')
  if [ "$hour" = "${BACKUP_HOUR_UTC:-2}" ] && [ "$last" != "$today" ]; then
    /usr/local/bin/backup.sh && last=$today || echo "backup FAILED $(date -u)"
  fi
  sleep 300
done
