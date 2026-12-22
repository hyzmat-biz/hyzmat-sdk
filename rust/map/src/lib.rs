//! Official Rust SDK for [Hyzmat Map](https://docs.hyzmat.biz/map): geocoding, routing, live
//! tracking and geofences for Turkmenistan.
//!
//! ```no_run
//! # async fn run() -> Result<(), hyzmat_map::HyzmatError> {
//! use hyzmat_map::{GeocodeParams, HyzmatMap};
//!
//! let map = HyzmatMap::from_env()?;
//! let found = map.geocode(GeocodeParams::new("Dermanhana")).await?;
//! for place in found.results {
//!     println!("{} ({}, {})", place.label, place.lat, place.lon);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Coordinates are WGS84 and longitude comes first ([`LonLat`]). The one exception is the `near`
//! text of geocoding, which is `lat,lon`: pass a [`LatLon`] and it is written correctly.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod account;
mod layers;
mod places;
mod routing;
mod tracking;
mod types;
mod webhook;

use std::sync::Arc;

use hyzmat_core::{Core, Options, ServiceConfig, env_var, segment};
use tokio::sync::OnceCell;

pub use account::*;
pub use hyzmat_core::{DEFAULT_TOLERANCE, HyzmatError, Pager, WebhookHeaders, reqwest, serde_json};
pub use layers::*;
pub use places::*;
pub use routing::*;
pub use tracking::*;
pub use types::*;
pub use webhook::*;

const CONFIG: ServiceConfig = ServiceConfig {
    service: "map",
    version: env!("CARGO_PKG_VERSION"),
    base_url: "https://map.hyzmat.biz",
    env: "HYZMAT_MAP_KEY",
};

/// The client of Hyzmat Map. Cheap to clone, and safe to share between threads.
///
/// Project data (layers, assets, trips, ...) belongs to one project. Set it with
/// [`HyzmatMapBuilder::project`] or `HYZMAT_MAP_PROJECT`; without it the client asks
/// [`ping`](Self::ping) once, on the first call that needs it.
#[derive(Debug, Clone)]
pub struct HyzmatMap {
    core: Core,
    project: Arc<OnceCell<String>>,
}

impl HyzmatMap {
    /// A client with this API key and the default settings.
    pub fn new(api_key: impl Into<String>) -> Result<Self, HyzmatError> {
        Self::builder().api_key(api_key).build()
    }

    /// A client with the key of the `HYZMAT_MAP_KEY` environment variable.
    pub fn from_env() -> Result<Self, HyzmatError> {
        Self::builder().build()
    }

    /// A client with your own settings.
    pub fn builder() -> HyzmatMapBuilder {
        HyzmatMapBuilder::default()
    }

    /// The path of something inside the project.
    async fn project_path(&self, rest: &str) -> Result<String, HyzmatError> {
        let project = self
            .project
            .get_or_try_init(|| async {
                self.ping().await?.project.ok_or_else(|| {
                    let message =
                        "This key has no project: set one with .project() or HYZMAT_MAP_PROJECT.";
                    HyzmatError::new(0, "project_required", message)
                })
            })
            .await?;
        Ok(format!("/api/v1/projects/{}{rest}", segment(project)))
    }
}

/// Settings of a [`HyzmatMap`] client.
#[derive(Debug, Clone, Default)]
pub struct HyzmatMapBuilder {
    options: Options,
    project: Option<String>,
}

impl HyzmatMapBuilder {
    hyzmat_core::builder_setters!();

    /// The project (`prj_…`). Without it, `HYZMAT_MAP_PROJECT` or the project of the key.
    pub fn project(mut self, id: impl Into<String>) -> Self {
        self.project = Some(id.into());
        self
    }

    /// Builds the client. Fails with code `missing_key` when there is no key.
    pub fn build(self) -> Result<HyzmatMap, HyzmatError> {
        let project = self
            .project
            .or_else(|| env_var("HYZMAT_MAP_PROJECT"))
            .filter(|id| !id.is_empty());
        Ok(HyzmatMap {
            core: Core::new(&CONFIG, self.options)?,
            project: Arc::new(OnceCell::new_with(project)),
        })
    }
}
