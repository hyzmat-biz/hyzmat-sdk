# hyzmat-track

Official Rust SDK for [Hyzmat Track](https://docs.hyzmat.biz/track): send events and releases from
your backend, read statistics and watch your websites.

Use it on your server only: the key is secret. The site key of the browser package does not work
here; make a secret key on the Keys page.

## Install

```sh
cargo add hyzmat-track
cargo add tokio --features macros,rt-multi-thread
```

Rust 1.88 or newer.

## Quick start

```rust,no_run
use hyzmat_track::{HyzmatTrack, ServerEvent};

#[tokio::main]
async fn main() -> Result<(), hyzmat_track::HyzmatError> {
    let track = HyzmatTrack::from_env()?; // reads HYZMAT_TRACK_KEY
    track.events().send(ServerEvent::new("order_paid").prop("amount", 120)).await?;
    Ok(())
}
```

Or pass the key yourself: `HyzmatTrack::new("htk_...")?`. `send` also takes a `Vec` of up to 50 events.

## Statistics and monitors

```rust,ignore
let overview = track.stats().overview(StatsParams::default().range(RangePreset::Last7Days)).await?;
println!("{} visitors", overview.data.current.visitors);

let monitor = track.monitors().create(NewMonitor::new("Website", "https://example.com")).await?;
let incidents = track.monitors().incidents(&monitor.monitor.id, Default::default()).await?;
```

## Errors

Every method returns `HyzmatError`:

```rust,ignore
match track.monitors().get(id).await {
    Err(error) if error.code() == "not_found" => println!("{}", error.message()),
    other => { other?; }
}
```

`status()` is the HTTP status, 0 when no answer came (`code()` is then `network` or `timeout`).

GET and DELETE requests are tried again twice on network errors, 408, 429 and 5xx answers. Sending
events is not repeated, so nothing is counted twice.

## Webhooks

A monitor with an `alert_webhook_url` calls it when it goes down or comes up. Pass the body exactly
as it arrived, before any JSON parsing:

```rust,ignore
use hyzmat_track::{DEFAULT_TOLERANCE, WebhookEvent, verify_webhook};

// `headers` is an `http::HeaderMap` (axum, hyper, ...), `body` the raw bytes.
match verify_webhook(&body, &headers, &secret, DEFAULT_TOLERANCE)? {
    WebhookEvent::MonitorDown { data, .. } => println!("{} is down", data.monitor.name),
    WebhookEvent::MonitorUp { data, .. } => println!("{} is back", data.monitor.name),
    _ => {}
}
```

With another web framework pass a closure: `&|name: &str| request.header(name).map(str::to_owned)`.

## Settings

```rust,ignore
let track = HyzmatTrack::builder()
    .timeout(Duration::from_secs(10))
    .max_retries(4)
    .build()?;
```

Also `api_key`, `base_url` and `http_client` (a `reqwest::Client`).

Full documentation: <https://docs.hyzmat.biz/track>
