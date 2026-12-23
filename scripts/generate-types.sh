#!/usr/bin/env bash
# Writes the TypeScript types of each API from its OpenAPI copy.
# A field with a default may be left out, so it stays optional.
set -euo pipefail
cd "$(dirname "$0")/.."
make() { bunx openapi-typescript "spec/$1.json" -o "$2" --default-non-nullable=false --root-types --root-types-no-schema-prefix --alphabetize > /dev/null; }
make sms js/sms/src/schema.ts &
make map js/map/src/schema.ts &
make pos js/pos/src/schema.ts &
make ota ../ota.hyzmat.biz/packages/updates/src/server/schema.ts &
make track ../hyzmat-track/sdk/track/src/server/schema.ts &
wait
