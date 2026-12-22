# hyzmat-map

Official Rust SDK for [Hyzmat Map](https://docs.hyzmat.biz/map): geocoding, routing, live tracking
and geofences for Turkmenistan.

## Install

```sh
cargo add hyzmat-map
cargo add tokio --features macros,rt-multi-thread
```

Rust 1.88 or newer.

## Quick start

```rust,no_run
use hyzmat_map::{GeocodeParams, HyzmatMap};

#[tokio::main]
async fn main() -> Result<(), hyzmat_map::HyzmatError> {
    let map = HyzmatMap::from_env()?; // reads HYZMAT_MAP_KEY
    let found = map.geocode(GeocodeParams::new("Dermanhana")).await?;
    for place in found.results {
        println!("{} ({}, {})", place.label, place.lat, place.lon);
    }
    Ok(())
}
```

Or pass the key yourself: `HyzmatMap::new("sk_...")?`.

**Coordinates** are `[lon, lat]`, longitude first. Only `near` of geocoding is `lat,lon`: pass
`LatLon::new(lat, lon)` and it is written correctly.

## Project

Layers, assets, trips and the rest belong to a project. The client asks for the project of your key
once. To set it yourself use `HYZMAT_MAP_PROJECT` or `HyzmatMap::builder().project("prj_...")`.

## Lists

`iterate` walks all pages:

```rust,ignore
let mut assets = map.assets().iterate(Default::default());
while let Some(asset) = assets.next().await {
    println!("{}", asset?.name);
}
```

## Errors

Every method returns `HyzmatError`:

```rust,ignore
match map.route(request).await {
    Err(error) if error.code() == "no_route" => println!("{}", error.message()),
    other => { other?; }
}
```

`status()` is the HTTP status, 0 when no answer came (`code()` is then `network` or `timeout`).

GET, PUT and DELETE requests are tried again twice on network errors, 408, 429 and 5xx answers.

## Webhooks

Pass the body exactly as it arrived, before any JSON parsing:

```rust,ignore
use hyzmat_map::{DEFAULT_TOLERANCE, WebhookEvent, verify_webhook};

// `headers` is an `http::HeaderMap` (axum, hyper, ...), `body` the raw bytes.
match verify_webhook(&body, &headers, &secret, DEFAULT_TOLERANCE)? {
    WebhookEvent::GeofenceEntered { data, .. } => println!("{} is in {}", data.asset, data.name),
    WebhookEvent::TripEnded { data, .. } => println!("{} drove {} m", data.asset, data.distance_m),
    _ => {}
}
```

With another web framework pass a closure: `&|name: &str| request.header(name).map(str::to_owned)`.

## Settings

```rust,ignore
let map = HyzmatMap::builder()
    .timeout(Duration::from_secs(10))
    .max_retries(4)
    .build()?;
```

Also `api_key`, `project`, `base_url` and `http_client` (a `reqwest::Client`).

Full documentation: <https://docs.hyzmat.biz/map>
