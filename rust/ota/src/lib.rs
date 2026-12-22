//! Official Rust SDK for [Hyzmat OTA](https://docs.hyzmat.biz/ota): publish over-the-air updates,
//! manage app builds and send push notifications.
//!
//! ```no_run
//! # async fn run() -> Result<(), hyzmat_ota::HyzmatError> {
//! use hyzmat_ota::{HyzmatOta, PushSendRequest, PushKind};
//!
//! let ota = HyzmatOta::from_env()?;
//! let push = PushSendRequest::new("shop", PushKind::Visible).title("Salam").body("We are back");
//! let sent = ota.push().send(push).await?;
//! println!("campaign {}", sent.campaign_id);
//! # Ok(())
//! # }
//! ```

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod resources;
mod types;

use std::sync::Arc;

use hyzmat_core::{Call, Core, Options, ServiceConfig, env_var, segment};
use tokio::sync::OnceCell;

pub use hyzmat_core::{HyzmatError, reqwest, serde_json};
pub use resources::*;
pub use types::*;

const CONFIG: ServiceConfig = ServiceConfig {
    service: "ota",
    version: env!("CARGO_PKG_VERSION"),
    base_url: "https://ota.hyzmat.biz/api",
    env: "HYZMAT_OTA_TOKEN",
};

/// The client of Hyzmat OTA. Cheap to clone, and safe to share between threads.
///
/// Most methods work on one app. Set it with [`HyzmatOtaBuilder::app`] or `HYZMAT_OTA_APP`;
/// without it the client asks [`whoami`](Self::whoami) once and uses the app of the token.
#[derive(Debug, Clone)]
pub struct HyzmatOta {
    core: Core,
    app: Arc<OnceCell<String>>,
}

impl HyzmatOta {
    /// A client with this token and the default settings.
    pub fn new(token: impl Into<String>) -> Result<Self, HyzmatError> {
        Self::builder().api_key(token).build()
    }

    /// A client with the token of the `HYZMAT_OTA_TOKEN` environment variable.
    pub fn from_env() -> Result<Self, HyzmatError> {
        Self::builder().build()
    }

    /// A client with your own settings.
    pub fn builder() -> HyzmatOtaBuilder {
        HyzmatOtaBuilder::default()
    }

    /// Show the token: its name, app and scopes.
    pub async fn whoami(&self) -> Result<TokenInfo, HyzmatError> {
        self.core.json(Call::get("/publish/whoami")).await
    }

    async fn app(&self) -> Result<&str, HyzmatError> {
        let app = self
            .app
            .get_or_try_init(|| async {
                self.whoami().await?.app.ok_or_else(|| {
                    let message = "This token has no app: set one with .app() or HYZMAT_OTA_APP.";
                    HyzmatError::new(0, "app_required", message)
                })
            })
            .await?;
        Ok(app)
    }

    /// `/publish/{app}` and what follows.
    async fn publish_path(&self, rest: &str) -> Result<String, HyzmatError> {
        Ok(format!("/publish/{}{rest}", segment(self.app().await?)))
    }
}

/// Settings of a [`HyzmatOta`] client.
#[derive(Debug, Clone, Default)]
pub struct HyzmatOtaBuilder {
    options: Options,
    app: Option<String>,
}

impl HyzmatOtaBuilder {
    hyzmat_core::builder_setters!();

    /// The app slug. Without it, `HYZMAT_OTA_APP` or the app of the token.
    pub fn app(mut self, slug: impl Into<String>) -> Self {
        self.app = Some(slug.into());
        self
    }

    /// Builds the client. Fails with code `missing_key` when there is no token.
    pub fn build(self) -> Result<HyzmatOta, HyzmatError> {
        let app = self
            .app
            .or_else(|| env_var("HYZMAT_OTA_APP"))
            .filter(|slug| !slug.is_empty());
        Ok(HyzmatOta {
            core: Core::new(&CONFIG, self.options)?,
            app: Arc::new(OnceCell::new_with(app)),
        })
    }
}
