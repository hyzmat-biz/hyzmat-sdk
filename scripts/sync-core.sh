#!/usr/bin/env bash
# Copies the TypeScript core into the two app packages that carry their own server client.
# `--check` changes nothing and fails when a copy differs.
set -euo pipefail
cd "$(dirname "$0")/.."
for target in ../ota.hyzmat.biz/packages/updates/src/server ../hyzmat-track/sdk/track/src/server; do
    if [ "${1:-}" = "--check" ]; then
        cmp js/core/src/index.ts "$target/core.ts"
    else
        mkdir -p "$target" && cp js/core/src/index.ts "$target/core.ts"
    fi
done
