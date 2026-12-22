# hyzmat-sms

Official Rust SDK for the [Hyzmat SMS gateway](https://docs.hyzmat.biz/sms): send and receive SMS.

## Install

```sh
cargo add hyzmat-sms
cargo add tokio --features macros,rt-multi-thread
```

Rust 1.88 or newer.

## Quick start

```rust,no_run
use hyzmat_sms::{HyzmatSms, SendMessage};

#[tokio::main]
async fn main() -> Result<(), hyzmat_sms::HyzmatError> {
    let sms = HyzmatSms::from_env()?; // reads HYZMAT_SMS_KEY
    let message = sms.messages().send(SendMessage::new("+99361234567", "Salam!")).await?;
    println!("{} is {}", message.id, message.status);
    Ok(())
}
```

Or pass the key yourself: `HyzmatSms::new("sk_...")?`.

## Lists

`list` gives one page, `iterate` walks all of them:

```rust,ignore
let mut messages = sms.messages().iterate(ListMessages::default().direction(Direction::In));
while let Some(message) = messages.next().await {
    println!("{}", message?.body);
}
```

## Errors

Every method returns `HyzmatError`:

```rust,ignore
match sms.messages().send(message).await {
    Err(error) if error.code() == "quota_exceeded" => println!("{}", error.message()),
    other => { other?; }
}
```

`status()` is the HTTP status, 0 when no answer came (`code()` is then `network` or `timeout`).

Safe requests are tried again twice on network errors, 408, 429 and 5xx answers. `send` adds an
`Idempotency-Key`, so a retry never sends an SMS twice. To keep that true across restarts of your
program, set your own: `SendMessage::new(to, body).idempotency_key("order-1042")`.

## Webhooks

Pass the body exactly as it arrived, before any JSON parsing:

```rust,ignore
use hyzmat_sms::{DEFAULT_TOLERANCE, WebhookEvent, verify_webhook};

// `headers` is an `http::HeaderMap` (axum, hyper, ...), `body` the raw bytes.
match verify_webhook(&body, &headers, &secret, DEFAULT_TOLERANCE)? {
    WebhookEvent::MessageReceived { data, .. } => println!("{:?}: {}", data.from, data.body),
    WebhookEvent::MessageDelivered { data, .. } => println!("{} arrived", data.id),
    _ => {}
}
```

With another web framework pass a closure: `&|name: &str| request.header(name).map(str::to_owned)`.

## Settings

```rust,ignore
let sms = HyzmatSms::builder()
    .timeout(Duration::from_secs(10))
    .max_retries(4)
    .build()?;
```

Also `api_key`, `base_url` and `http_client` (a `reqwest::Client`, for example with a proxy).

Full documentation: <https://docs.hyzmat.biz/sms>
