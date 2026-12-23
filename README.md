# Hyzmat SDKs

The official packages for the Hyzmat services: SMS, maps, app updates (OTA), shops (POS) and analytics (Track).

| Service | TypeScript | Python | Rust | Go |
| --- | --- | --- | --- | --- |
| SMS | [`@hyzmat/sms`](js/sms) | [`hyzmat-sms`](python/sms) | [`hyzmat-sms`](rust/sms) | [`hyzmat-go/sms`](https://github.com/hyzmat-biz/hyzmat-go) |
| Map | [`@hyzmat/map`](js/map) | [`hyzmat-map`](python/map) | [`hyzmat-map`](rust/map) | [`hyzmat-go/map`](https://github.com/hyzmat-biz/hyzmat-go) |
| OTA | [`@hyzmat/ota`](https://www.npmjs.com/package/@hyzmat/ota) | [`hyzmat-ota`](python/ota) | [`hyzmat-ota`](rust/ota) | [`hyzmat-go/ota`](https://github.com/hyzmat-biz/hyzmat-go) |
| POS | [`@hyzmat/pos`](js/pos) | [`hyzmat-pos`](python/pos) | [`hyzmat-pos`](rust/pos) | [`hyzmat-go/pos`](https://github.com/hyzmat-biz/hyzmat-go) |
| Track | [`@hyzmat/track`](https://www.npmjs.com/package/@hyzmat/track) | [`hyzmat-track`](python/track) | [`hyzmat-track`](rust/track) | [`hyzmat-go/track`](https://github.com/hyzmat-biz/hyzmat-go) |

Guides and the API reference: [docs.hyzmat.biz](https://docs.hyzmat.biz)

## In this repository

- `spec/` holds the OpenAPI description of each service. The services own these files; `scripts/sync-spec.sh` copies them here.
- `js/core`, `python/core` and `rust/core` hold what the clients share: keys, retries, errors, paging and webhook signatures.

```sh
bun install && bun run check                # TypeScript
cd python && uv run pytest                  # Python
cd rust && cargo test                       # Rust
```

MIT
