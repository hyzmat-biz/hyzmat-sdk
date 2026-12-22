use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use reqwest::header::HeaderMap;
use serde::Deserialize;
use serde_json::Value;
use sha2::Sha256;

use crate::HyzmatError;

/// How old a webhook may be, unless you say otherwise: 5 minutes.
pub const DEFAULT_TOLERANCE: Duration = Duration::from_secs(300);

/// Where the webhook headers come from.
///
/// Implemented for `http::HeaderMap` (axum, hyper, reqwest, ...), for lists of `(name, value)` pairs
/// and for closures: `|name: &str| request.header(name).map(str::to_owned)`.
pub trait WebhookHeaders {
    /// The value of a header. `name` is in lower case; matching ignores case.
    fn header(&self, name: &str) -> Option<String>;
}

impl WebhookHeaders for HeaderMap {
    fn header(&self, name: &str) -> Option<String> {
        self.get(name)?.to_str().ok().map(str::to_owned)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> WebhookHeaders for [(K, V)] {
    fn header(&self, name: &str) -> Option<String> {
        self.iter()
            .find(|(key, _)| key.as_ref().eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_ref().to_owned())
    }
}

impl<K: AsRef<str>, V: AsRef<str>, const N: usize> WebhookHeaders for [(K, V); N] {
    fn header(&self, name: &str) -> Option<String> {
        self.as_slice().header(name)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> WebhookHeaders for Vec<(K, V)> {
    fn header(&self, name: &str) -> Option<String> {
        self.as_slice().header(name)
    }
}

impl<F: Fn(&str) -> Option<String>> WebhookHeaders for F {
    fn header(&self, name: &str) -> Option<String> {
        self(name)
    }
}

/// Checks that a webhook really comes from Hyzmat.
///
/// Pass the body exactly as it arrived, not parsed JSON. Fails with code `invalid_signature`.
pub fn verify_webhook<H: WebhookHeaders + ?Sized>(
    raw_body: &[u8],
    headers: &H,
    secret: &str,
    tolerance: Duration,
) -> Result<(), HyzmatError> {
    verify_webhook_at(raw_body, headers, secret, tolerance, SystemTime::now())
}

/// [`verify_webhook`] with a clock of your choice, for tests.
pub fn verify_webhook_at<H: WebhookHeaders + ?Sized>(
    raw_body: &[u8],
    headers: &H,
    secret: &str,
    tolerance: Duration,
    now: SystemTime,
) -> Result<(), HyzmatError> {
    let bad = |why: &str| HyzmatError::new(0, "invalid_signature", why);
    let header = |name| headers.header(name).filter(|value| !value.is_empty());
    let (Some(timestamp), Some(signature)) =
        (header("x-hyzmat-timestamp"), header("x-hyzmat-signature"))
    else {
        return Err(bad("The signature headers are missing."));
    };

    let now = now
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    let digits = timestamp.len() <= 12 && timestamp.bytes().all(|byte| byte.is_ascii_digit());
    let sent = timestamp.parse::<u64>().ok().filter(|_| digits);
    if !sent.is_some_and(|sent| (now - sent as f64).abs() <= tolerance.as_secs_f64()) {
        return Err(bad(
            "The webhook is too old, or the clock of this server is wrong.",
        ));
    }

    let mismatch =
        || bad("The signature does not match. Check the webhook secret and pass the raw body.");
    if secret.is_empty() {
        return Err(mismatch());
    }
    let tag = signature
        .strip_prefix("sha256=")
        .and_then(decode_hex)
        .ok_or_else(mismatch)?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|_| mismatch())?;
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(raw_body);
    // `verify_slice` compares in constant time.
    mac.verify_slice(&tag).map_err(|_| mismatch())
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let digit = |byte: u8| match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    };
    if !text.len().is_multiple_of(2) {
        return None;
    }
    text.as_bytes()
        .chunks(2)
        .map(|pair| Some((digit(pair[0])? << 4) | digit(pair[1])?))
        .collect()
}

/// The outer part of every webhook body.
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookEnvelope {
    /// The event name, for example `message.received`.
    pub event: String,
    /// When it happened, as SMS sends it.
    #[serde(default)]
    pub created_at: Option<String>,
    /// When it happened, as Map sends it.
    #[serde(default)]
    pub at: Option<String>,
    /// The event's own fields.
    #[serde(default)]
    pub data: Value,
}

/// Reads the outer part of a verified webhook body. Fails with code `invalid_payload`.
pub fn webhook_envelope(raw_body: &[u8]) -> Result<WebhookEnvelope, HyzmatError> {
    serde_json::from_slice(raw_body).map_err(|error| {
        HyzmatError::new(
            0,
            "invalid_payload",
            "The webhook body is not a Hyzmat event.",
        )
        .with_source(error)
    })
}
