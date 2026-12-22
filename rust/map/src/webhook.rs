use std::time::Duration;

use hyzmat_core::{HyzmatError, WebhookEnvelope, WebhookHeaders, webhook_envelope};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::LatLon;

/// The data of `asset.created`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetCreatedData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Name of the asset.
    pub name: String,
}

/// The data of `asset.deleted`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetDeletedData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
}

/// The data of `asset.online`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetOnlineData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub ts: i64,
}

/// The data of `asset.offline`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetOfflineData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub ts: i64,
    /// Epoch milliseconds.
    pub last_seen: i64,
}

/// The data of `geofence.entered`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GeofenceData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub ts: i64,
    /// `gfn_…` id.
    pub geofence: String,
    /// Name of the geofence.
    pub name: String,
}

/// The data of `geofence.exited` and `geofence.dwell`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GeofenceStayData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub ts: i64,
    /// `gfn_…` id.
    pub geofence: String,
    /// Name of the geofence.
    pub name: String,
    /// Time inside, milliseconds.
    pub dwell_ms: i64,
}

/// The data of `speed.exceeded`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpeedData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub ts: i64,
    /// Metres per second.
    pub speed: f64,
    /// Metres per second.
    pub limit: f64,
}

/// The data of `trip.started`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TripStartedData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub ts: i64,
    /// `trp_…` id.
    pub trip: String,
    /// Epoch milliseconds.
    pub started_at: i64,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
}

/// The data of `trip.ended`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TripEndedData {
    /// `prj_…` id.
    pub project: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub ts: i64,
    /// `trp_…` id.
    pub trip: String,
    /// Epoch milliseconds.
    pub started_at: i64,
    /// Epoch milliseconds.
    pub ended_at: i64,
    /// Metres.
    pub distance_m: i64,
    /// Metres per second.
    pub max_speed: f64,
    /// Where it ended.
    pub end: LatLon,
}

/// The data of `feature.created`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FeaturesCreatedData {
    /// `prj_…` id.
    pub project: String,
    /// `lyr_…` id.
    pub layer: String,
    /// How many.
    pub count: i64,
    /// `ftr_…` ids.
    pub ids: Vec<String>,
}

/// The data of `feature.updated` and `feature.deleted`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FeatureData {
    /// `prj_…` id.
    pub project: String,
    /// `lyr_…` id.
    pub layer: String,
    /// `ftr_…` id.
    pub id: String,
}

/// The data of `layer.imported`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LayerImportedData {
    /// `prj_…` id.
    pub project: String,
    /// `lyr_…` id.
    pub layer: String,
    /// Number of features.
    pub count: i64,
}

/// An event of a webhook. `at` is an RFC 3339 time.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[allow(clippy::large_enum_variant, missing_docs)]
pub enum WebhookEvent {
    /// `asset.created`
    AssetCreated { at: String, data: AssetCreatedData },
    /// `asset.deleted`
    AssetDeleted { at: String, data: AssetDeletedData },
    /// `asset.online`
    AssetOnline { at: String, data: AssetOnlineData },
    /// `asset.offline`
    AssetOffline { at: String, data: AssetOfflineData },
    /// `geofence.entered`
    GeofenceEntered { at: String, data: GeofenceData },
    /// `geofence.exited`
    GeofenceExited { at: String, data: GeofenceStayData },
    /// `geofence.dwell`
    GeofenceDwell { at: String, data: GeofenceStayData },
    /// `speed.exceeded`
    SpeedExceeded { at: String, data: SpeedData },
    /// `trip.started`
    TripStarted { at: String, data: TripStartedData },
    /// `trip.ended`
    TripEnded { at: String, data: TripEndedData },
    /// `feature.created`
    FeatureCreated {
        at: String,
        data: FeaturesCreatedData,
    },
    /// `feature.updated`
    FeatureUpdated { at: String, data: FeatureData },
    /// `feature.deleted`
    FeatureDeleted { at: String, data: FeatureData },
    /// `layer.imported`
    LayerImported { at: String, data: LayerImportedData },
    /// `ping`, sent by [`Webhooks::test`](crate::Webhooks::test).
    Ping { at: String },
    /// An event, or a shape of its data, that this version of the SDK does not know.
    Unknown {
        event: String,
        at: Option<String>,
        data: Value,
    },
}

impl WebhookEvent {
    /// The event name, for example `geofence.entered`.
    pub fn event(&self) -> &str {
        match self {
            Self::AssetCreated { .. } => "asset.created",
            Self::AssetDeleted { .. } => "asset.deleted",
            Self::AssetOnline { .. } => "asset.online",
            Self::AssetOffline { .. } => "asset.offline",
            Self::GeofenceEntered { .. } => "geofence.entered",
            Self::GeofenceExited { .. } => "geofence.exited",
            Self::GeofenceDwell { .. } => "geofence.dwell",
            Self::SpeedExceeded { .. } => "speed.exceeded",
            Self::TripStarted { .. } => "trip.started",
            Self::TripEnded { .. } => "trip.ended",
            Self::FeatureCreated { .. } => "feature.created",
            Self::FeatureUpdated { .. } => "feature.updated",
            Self::FeatureDeleted { .. } => "feature.deleted",
            Self::LayerImported { .. } => "layer.imported",
            Self::Ping { .. } => "ping",
            Self::Unknown { event, .. } => event,
        }
    }

    fn read(envelope: WebhookEnvelope) -> Self {
        fn typed<T: DeserializeOwned>(data: &Value) -> Option<T> {
            T::deserialize(data).ok()
        }
        let WebhookEnvelope {
            event, at, data, ..
        } = envelope;
        let known = at.clone().and_then(|at| {
            Some(match event.as_str() {
                "asset.created" => Self::AssetCreated {
                    at,
                    data: typed(&data)?,
                },
                "asset.deleted" => Self::AssetDeleted {
                    at,
                    data: typed(&data)?,
                },
                "asset.online" => Self::AssetOnline {
                    at,
                    data: typed(&data)?,
                },
                "asset.offline" => Self::AssetOffline {
                    at,
                    data: typed(&data)?,
                },
                "geofence.entered" => Self::GeofenceEntered {
                    at,
                    data: typed(&data)?,
                },
                "geofence.exited" => Self::GeofenceExited {
                    at,
                    data: typed(&data)?,
                },
                "geofence.dwell" => Self::GeofenceDwell {
                    at,
                    data: typed(&data)?,
                },
                "speed.exceeded" => Self::SpeedExceeded {
                    at,
                    data: typed(&data)?,
                },
                "trip.started" => Self::TripStarted {
                    at,
                    data: typed(&data)?,
                },
                "trip.ended" => Self::TripEnded {
                    at,
                    data: typed(&data)?,
                },
                "feature.created" => Self::FeatureCreated {
                    at,
                    data: typed(&data)?,
                },
                "feature.updated" => Self::FeatureUpdated {
                    at,
                    data: typed(&data)?,
                },
                "feature.deleted" => Self::FeatureDeleted {
                    at,
                    data: typed(&data)?,
                },
                "layer.imported" => Self::LayerImported {
                    at,
                    data: typed(&data)?,
                },
                "ping" => Self::Ping { at },
                _ => return None,
            })
        });
        known.unwrap_or(Self::Unknown { event, at, data })
    }
}

/// Checks that a webhook really comes from Hyzmat and returns its event.
///
/// Pass the body exactly as it arrived (not parsed JSON), the request headers, the webhook secret and
/// how old it may be, usually [`DEFAULT_TOLERANCE`](crate::DEFAULT_TOLERANCE).
/// Fails with code `invalid_signature`.
pub fn verify_webhook<H: WebhookHeaders + ?Sized>(
    raw_body: impl AsRef<[u8]>,
    headers: &H,
    secret: &str,
    tolerance: Duration,
) -> Result<WebhookEvent, HyzmatError> {
    let body = raw_body.as_ref();
    hyzmat_core::verify_webhook(body, headers, secret, tolerance)?;
    webhook_envelope(body).map(WebhookEvent::read)
}
