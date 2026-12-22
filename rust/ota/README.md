# hyzmat-ota

Official Rust SDK for [Hyzmat OTA](https://docs.hyzmat.biz/ota): publish over-the-air updates, manage
app builds and send push notifications.

## Install

```sh
cargo add hyzmat-ota
cargo add tokio --features macros,rt-multi-thread
```

Rust 1.88 or newer.

## Quick start

```rust,no_run
use hyzmat_ota::{HyzmatOta, PushKind, PushSendRequest};

#[tokio::main]
async fn main() -> Result<(), hyzmat_ota::HyzmatError> {
    let ota = HyzmatOta::from_env()?; // reads HYZMAT_OTA_TOKEN
    let push = PushSendRequest::new("shop", PushKind::Visible).title("Salam").body("We are back");
    let sent = ota.push().send(push).await?;
    println!("campaign {}", sent.campaign_id);
    Ok(())
}
```

Or pass the token yourself: `HyzmatOta::new("...")?`.

## App

Updates and builds belong to an app. The client asks for the app of your token once. An account token
has none: set `HYZMAT_OTA_APP` or `HyzmatOta::builder().app("shop")`.

## Publish an update

```rust,ignore
// Upload only what the server does not have. A hash is the SHA-256 of the file, base64url without padding.
let missing = ota.assets().check([bundle_hash.as_str()]).await?.missing;
for hash in &missing {
    ota.assets().upload(hash, bundle.clone(), Default::default()).await?;
}

let android = PublishPlatform::new(Platform::Android, "1.4.0", HashRef::new(bundle_hash));
ota.updates().publish(PublishRequest::new("production", [android])).await?;
```

## Errors

Every method returns `HyzmatError`:

```rust,ignore
match ota.updates().publish(update).await {
    Err(error) if error.code() == "assets_missing" => println!("upload the files first"),
    other => { other?; }
}
```

`status()` is the HTTP status, 0 when no answer came (`code()` is then `network` or `timeout`).

GET and PUT requests are tried again twice on network errors, 408, 429 and 5xx answers. `push().send`
adds an `Idempotency-Key`, so a retry never sends a push twice.

## Webhooks

Hyzmat OTA signs its webhooks in its own way, and this crate has no check for them. See
<https://docs.hyzmat.biz/ota/api>.

## Settings

```rust,ignore
let ota = HyzmatOta::builder()
    .timeout(Duration::from_secs(120))
    .max_retries(4)
    .build()?;
```

Also `api_key`, `app`, `base_url` and `http_client` (a `reqwest::Client`). Raise the timeout when you
upload large files.

Full documentation: <https://docs.hyzmat.biz/ota>
