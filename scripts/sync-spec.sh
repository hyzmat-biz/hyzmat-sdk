#!/usr/bin/env bash
# Copies every service's OpenAPI file here. The SDK types and tests are made from these copies.
# `--check` changes nothing and fails when a copy differs.
set -euo pipefail
cd "$(dirname "$0")/.."
while read -r name project; do
    if [ "${1:-}" = "--check" ]; then
        cmp "../$project/docs/openapi.json" "spec/$name.json"
    else
        cp "../$project/docs/openapi.json" "spec/$name.json"
    fi
done <<'LIST'
sms sms.hyzmat.biz
map map.hyzmat.biz
ota ota.hyzmat.biz
pos pos.hyzmat.biz
track hyzmat-track
LIST
