//! Official Rust SDK for [Hyzmat Track](https://docs.hyzmat.biz/track): send events and releases
//! from your backend, read statistics and watch your websites.
//!
//! ```no_run
//! # async fn run() -> Result<(), hyzmat_track::HyzmatError> {
//! use hyzmat_track::{HyzmatTrack, ServerEvent};
//!
//! let track = HyzmatTrack::from_env()?;
//! track.events().send(ServerEvent::new("order_paid").prop("amount", 120)).await?;
//! # Ok(())
//! # }
//! ```
//!
//! Use it on your server only: the key is secret.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod events;
mod monitors;
mod stats;
mod webhook;

use hyzmat_core::{Core, Options, ServiceConfig};

pub use events::*;
pub use hyzmat_core::{DEFAULT_TOLERANCE, HyzmatError, WebhookHeaders, reqwest, serde_json};
pub use monitors::*;
pub use stats::*;
pub use webhook::*;

const CONFIG: ServiceConfig = ServiceConfig {
    service: "track",
    version: env!("CARGO_PKG_VERSION"),
    base_url: "https://track.hyzmat.biz/api/v1",
    env: "HYZMAT_TRACK_KEY",
};

/// The client of Hyzmat Track. Cheap to clone, and safe to share between threads.
#[derive(Debug, Clone)]
pub struct HyzmatTrack {
    core: Core,
}

impl HyzmatTrack {
    /// A client with this secret key and the default settings.
    pub fn new(api_key: impl Into<String>) -> Result<Self, HyzmatError> {
        Self::builder().api_key(api_key).build()
    }

    /// A client with the key of the `HYZMAT_TRACK_KEY` environment variable.
    pub fn from_env() -> Result<Self, HyzmatError> {
        Self::builder().build()
    }

    /// A client with your own settings.
    pub fn builder() -> HyzmatTrackBuilder {
        HyzmatTrackBuilder::default()
    }
}

/// Settings of a [`HyzmatTrack`] client.
#[derive(Debug, Clone, Default)]
pub struct HyzmatTrackBuilder {
    options: Options,
}

impl HyzmatTrackBuilder {
    hyzmat_core::builder_setters!();

    /// Builds the client. Fails with code `missing_key` when there is no key.
    pub fn build(self) -> Result<HyzmatTrack, HyzmatError> {
        Ok(HyzmatTrack {
            core: Core::new(&CONFIG, self.options)?,
        })
    }
}
