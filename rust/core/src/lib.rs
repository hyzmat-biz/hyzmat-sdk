//! The shared HTTP core of the Hyzmat SDKs.
//!
//! You do not use this crate yourself: take `hyzmat-sms`, `hyzmat-map` or `hyzmat-ota`,
//! which re-export everything you need from here.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod client;
mod error;
mod macros;
mod pager;
mod webhook;

pub use client::{Call, Core, Options, ServiceConfig, env_var, idempotency_key, pause, segment};
pub use error::HyzmatError;
pub use pager::{Page, Pager};
pub use webhook::{
    DEFAULT_TOLERANCE, WebhookEnvelope, WebhookHeaders, verify_webhook, verify_webhook_at,
    webhook_envelope,
};

pub use reqwest;
pub use serde_json;
