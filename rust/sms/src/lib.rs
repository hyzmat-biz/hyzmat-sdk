//! Official Rust SDK for the [Hyzmat SMS gateway](https://docs.hyzmat.biz/sms).
//!
//! ```no_run
//! # async fn run() -> Result<(), hyzmat_sms::HyzmatError> {
//! use hyzmat_sms::{HyzmatSms, SendMessage};
//!
//! let sms = HyzmatSms::from_env()?;
//! let message = sms.messages().send(SendMessage::new("+99361234567", "Salam!")).await?;
//! println!("{} is {}", message.id, message.status);
//! # Ok(())
//! # }
//! ```

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod resources;
mod types;
mod webhook;

use hyzmat_core::{Call, Core, Options, ServiceConfig};

pub use hyzmat_core::{DEFAULT_TOLERANCE, HyzmatError, Pager, WebhookHeaders, reqwest, serde_json};
pub use resources::{Devices, Messages, Webhooks};
pub use types::*;
pub use webhook::{DeviceStatus, TestData, WebhookEvent, verify_webhook};

const CONFIG: ServiceConfig = ServiceConfig {
    service: "sms",
    version: env!("CARGO_PKG_VERSION"),
    base_url: "https://sms.hyzmat.biz/api/v1",
    env: "HYZMAT_SMS_KEY",
};

/// The client of the SMS gateway. Cheap to clone, and safe to share between threads.
#[derive(Debug, Clone)]
pub struct HyzmatSms {
    core: Core,
}

impl HyzmatSms {
    /// A client with this API key and the default settings.
    pub fn new(api_key: impl Into<String>) -> Result<Self, HyzmatError> {
        Self::builder().api_key(api_key).build()
    }

    /// A client with the key of the `HYZMAT_SMS_KEY` environment variable.
    pub fn from_env() -> Result<Self, HyzmatError> {
        Self::builder().build()
    }

    /// A client with your own settings.
    pub fn builder() -> HyzmatSmsBuilder {
        HyzmatSmsBuilder::default()
    }

    /// Send, list, read, cancel and retry messages.
    pub fn messages(&self) -> Messages<'_> {
        Messages { core: &self.core }
    }

    /// The phones linked to the project.
    pub fn devices(&self) -> Devices<'_> {
        Devices { core: &self.core }
    }

    /// The webhooks of the project.
    pub fn webhooks(&self) -> Webhooks<'_> {
        Webhooks { core: &self.core }
    }

    /// How many messages are waiting, and how fast the phones can clear them.
    pub async fn queue(&self) -> Result<Queue, HyzmatError> {
        self.core.json(Call::get("/queue")).await
    }

    /// Messages per day.
    pub async fn stats(&self, params: StatsParams) -> Result<Stats, HyzmatError> {
        self.core.json(Call::get("/stats").query(&params)?).await
    }
}

/// Settings of a [`HyzmatSms`] client.
#[derive(Debug, Clone, Default)]
pub struct HyzmatSmsBuilder {
    options: Options,
}

impl HyzmatSmsBuilder {
    hyzmat_core::builder_setters!();

    /// Builds the client. Fails with code `missing_key` when there is no key.
    pub fn build(self) -> Result<HyzmatSms, HyzmatError> {
        Ok(HyzmatSms {
            core: Core::new(&CONFIG, self.options)?,
        })
    }
}
