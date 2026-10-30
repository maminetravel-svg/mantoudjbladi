#!/usr/bin/env bash
# Monthly: cut a fresh Algeria extract from the Protomaps daily build (plan 11.1).
# Cron: 0 3 1 * * /srv/mfb/infra/scripts/update-tiles.sh /srv/mfb/tiles
set -euo pipefail
out_dir=${1:-/srv/mfb/tiles}
maxzoom=${MAXZOOM:-14}
region=$(dirname "$0")/algeria-bbox.geojson
command -v pmtiles >/dev/null || { echo "install go-pmtiles: https://github.com/protomaps/go-pmtiles/releases"; exit 1; }

build=$(curl -fsS https://build-metadata.protomaps.dev/builds.json | grep -o '"key":"[0-9]*\.pmtiles"' | tail -1 | cut -d'"' -f4)
echo "extracting from $build (maxzoom $maxzoom)"
tmp=$(mktemp -d)
pmtiles extract "https://build.protomaps.com/$build" "$tmp/algeria.pmtiles" --region="$region" --maxzoom="$maxzoom" --download-threads=4
pmtiles verify "$tmp/algeria.pmtiles"
mv "$tmp/algeria.pmtiles" "$out_dir/algeria.pmtiles.new"
mv "$out_dir/algeria.pmtiles.new" "$out_dir/algeria.pmtiles"   # atomic swap
du -h "$out_dir/algeria.pmtiles"
