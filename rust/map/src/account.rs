use hyzmat_core::{Call, HyzmatError};
use serde::{Deserialize, Serialize};

use crate::HyzmatMap;

hyzmat_core::string_enum! {
    /// The kind of a key.
    pub enum KeyKind {
        Publishable = "pk",
        Secret = "sk",
        Device = "device",
        Session = "session",
    }
}

/// What this key is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ping {
    /// Kind of key.
    pub kind: KeyKind,
    /// `prj_…` id of the key's project.
    pub project: Option<String>,
}

/// A short-lived token for map tiles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MapToken {
    /// The token.
    pub token: String,
    /// Expiry.
    pub expires: i64,
    /// Key id.
    pub kid: String,
    /// Base URL of the tiles.
    pub base: String,
    /// URL of the map style.
    pub style_url: String,
}

hyzmat_core::string_enum! {
    /// Events a webhook can receive.
    pub enum WebhookEventName {
        AssetCreated = "asset.created",
        AssetDeleted = "asset.deleted",
        AssetOnline = "asset.online",
        AssetOffline = "asset.offline",
        GeofenceEntered = "geofence.entered",
        GeofenceExited = "geofence.exited",
        GeofenceDwell = "geofence.dwell",
        SpeedExceeded = "speed.exceeded",
        TripStarted = "trip.started",
        TripEnded = "trip.ended",
        FeatureCreated = "feature.created",
        FeatureUpdated = "feature.updated",
        FeatureDeleted = "feature.deleted",
        LayerImported = "layer.imported",
        All = "*",
    }
}

/// An address that receives events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Webhook {
    /// Webhook id.
    pub id: i64,
    /// Your URL.
    pub url: String,
    /// `whsec_…`; signs deliveries. Keep it on your server.
    pub secret: String,
    /// `["*"]` means every event.
    pub events: Vec<WebhookEventName>,
    /// Whether it receives events.
    pub active: bool,
    /// RFC 3339 time.
    pub created_at: String,
    /// Internal number.
    pub project_id: Option<i64>,
}

hyzmat_core::params! {
    /// A new webhook.
    pub struct WebhookCreate {
        required {
            /// Public `https` address in production.
            url: String,
        }
        optional {
            /// Empty or `*` means every event.
            events: Vec<WebhookEventName>,
        }
    }
}

hyzmat_core::params! {
    /// Changes of a webhook. Only what you set changes.
    pub struct WebhookUpdate {
        into {
            /// Your URL.
            url: String,
        }
        optional {
            /// Empty or `*` means every event.
            events: Vec<WebhookEventName>,
            /// Switch it off or on.
            active: bool,
        }
    }
}

hyzmat_core::string_enum! {
    /// How a delivery went.
    pub enum DeliveryStatus {
        Pending = "pending",
        Ok = "ok",
        Failed = "failed",
    }
}

/// One attempt to deliver an event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Delivery {
    /// Delivery id.
    pub id: i64,
    /// Event name.
    pub event: String,
    /// How it went.
    pub status: DeliveryStatus,
    /// Number of tries.
    pub attempts: i64,
    /// HTTP status of the last try.
    pub last_status: Option<i64>,
    /// Error of the last try.
    pub last_error: String,
    /// RFC 3339 time.
    pub created_at: String,
    /// RFC 3339 time.
    pub delivered_at: Option<String>,
}

hyzmat_core::params! {
    /// Which days, as `YYYY-MM-DD`.
    pub struct UsageParams {
        into {
            /// Default 30 days back.
            from: String,
            /// Default today.
            to: String,
        }
    }
}

/// Usage of one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DayUsage {
    /// `YYYY-MM-DD`.
    pub day: String,
    /// Position points.
    pub points: i64,
    /// Tile tokens.
    pub tile_tokens: i64,
    /// API calls.
    pub api_calls: i64,
}

/// Sums over the range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UsageTotals {
    /// Position points.
    pub points: i64,
    /// Tile tokens.
    pub tile_tokens: i64,
    /// API calls.
    pub api_calls: i64,
}

/// Limits of the plan. 0 means unlimited.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UsageLimits {
    /// Points per second.
    pub max_points_per_sec: i64,
    /// Devices.
    pub max_devices: i64,
    /// Viewers.
    pub max_viewers: i64,
    /// Map tokens per minute.
    pub max_map_tokens_per_min: i64,
}

/// Daily usage of a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usage {
    /// First day.
    pub from: String,
    /// Last day.
    pub to: String,
    /// One row per day.
    pub items: Vec<DayUsage>,
    /// Sums.
    pub totals: UsageTotals,
    /// Limits.
    pub limits: UsageLimits,
}

/// Number of assets by state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetCounts {
    /// All.
    pub total: i64,
    /// Sending points.
    pub online: i64,
    /// Quiet for a short while.
    pub idle: i64,
    /// Not seen.
    pub offline: i64,
    /// Switched off.
    pub disabled: i64,
}

/// Number of keys by use.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KeyCounts {
    /// Not revoked.
    pub active: i64,
    /// Used in the last 7 days.
    pub used_7d: i64,
    /// Never used.
    pub never_used: i64,
}

/// Events of one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DayCount {
    /// `YYYY-MM-DD`.
    pub day: String,
    /// Number of events.
    pub count: i64,
}

/// Events of one type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TypeCount {
    /// Event type.
    pub r#type: String,
    /// Number of events.
    pub count: i64,
}

/// An asset with many events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TopAsset {
    /// `ast_…` id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Number of events.
    pub events: i64,
    /// Epoch milliseconds.
    pub last_seen_at: Option<i64>,
}

/// Events of one geofence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GeofenceCounts {
    /// `gfn_…` id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Entries.
    pub entered: i64,
    /// Exits.
    pub exited: i64,
    /// Long stays.
    pub dwell: i64,
}

/// Dashboard numbers of a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProjectStats {
    /// Assets.
    pub assets: AssetCounts,
    /// Keys.
    pub keys: KeyCounts,
    /// Usage by day.
    pub usage_per_day: Vec<DayUsage>,
    /// Events by day.
    pub events_per_day: Vec<DayCount>,
    /// Events by type.
    pub events_by_type: Vec<TypeCount>,
    /// Busiest assets.
    pub top_assets: Vec<TopAsset>,
    /// Geofences.
    pub geofences: Vec<GeofenceCounts>,
}

/// What a viewer may see. Make it with [`assets`](Self::assets()), [`bbox`](Self::bbox()) or
/// [`all`](Self::all()).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ViewerTokenRequest {
    /// Only these assets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<Vec<String>>,
    /// Only this box, `[minLon, minLat, maxLon, maxLat]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<[f64; 4]>,
    /// Everything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
    /// Lifetime in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u32>,
    /// Only for dashboard sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

impl ViewerTokenRequest {
    const EMPTY: Self = Self {
        assets: None,
        bbox: None,
        all: None,
        ttl: None,
        project: None,
    };

    /// A token for these assets.
    pub fn assets(ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            assets: Some(ids.into_iter().map(Into::into).collect()),
            ..Self::EMPTY
        }
    }

    /// A token for this box, `[minLon, minLat, maxLon, maxLat]`.
    pub fn bbox(bbox: [f64; 4]) -> Self {
        Self {
            bbox: Some(bbox),
            ..Self::EMPTY
        }
    }

    /// A token for everything.
    pub fn all() -> Self {
        Self {
            all: Some(true),
            ..Self::EMPTY
        }
    }

    /// Lifetime in seconds.
    pub fn ttl(mut self, seconds: u32) -> Self {
        self.ttl = Some(seconds);
        self
    }

    /// The project; only for dashboard sessions.
    pub fn project(mut self, id: impl Into<String>) -> Self {
        self.project = Some(id.into());
        self
    }
}

/// What a viewer token allows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ViewerScope {
    /// The text `all`.
    All(String),
    /// These assets.
    Assets {
        /// Asset ids.
        assets: Vec<String>,
    },
    /// This box.
    Bbox {
        /// `[minLon, minLat, maxLon, maxLat]`.
        bbox: Vec<f64>,
    },
    /// A scope this version of the SDK does not know.
    Other(serde_json::Value),
}

/// A short-lived token for a viewer of live positions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ViewerToken {
    /// The token.
    pub token: String,
    /// Expiry, epoch **seconds**.
    pub expires: i64,
    /// `prj_…` id.
    pub project: String,
    /// What it allows.
    pub scope: ViewerScope,
}

impl HyzmatMap {
    /// What is this key?
    pub async fn ping(&self) -> Result<Ping, HyzmatError> {
        self.core.json(Call::get("/api/v1/ping")).await
    }

    /// Get a map tile token.
    pub async fn token(&self) -> Result<MapToken, HyzmatError> {
        self.core.json(Call::get("/api/v1/map/token")).await
    }

    /// Addresses that receive events.
    pub fn webhooks(&self) -> Webhooks<'_> {
        Webhooks { map: self }
    }

    /// Daily usage of the project.
    pub async fn usage(&self, params: UsageParams) -> Result<Usage, HyzmatError> {
        let path = self.project_path("/usage").await?;
        self.core.json(Call::get(path).query(&params)?).await
    }

    /// Dashboard numbers of the project.
    pub async fn stats(&self) -> Result<ProjectStats, HyzmatError> {
        let path = self.project_path("/stats").await?;
        self.core.json(Call::get(path)).await
    }

    /// Short-lived tokens for viewers.
    pub fn viewer_tokens(&self) -> ViewerTokens<'_> {
        ViewerTokens { map: self }
    }
}

/// Addresses that receive events.
#[derive(Debug, Clone, Copy)]
pub struct Webhooks<'a> {
    map: &'a HyzmatMap,
}

impl Webhooks<'_> {
    async fn path(&self, id: i64, rest: &str) -> Result<String, HyzmatError> {
        self.map
            .project_path(&format!("/webhooks/{id}{rest}"))
            .await
    }

    /// List webhooks.
    pub async fn list(&self) -> Result<Vec<Webhook>, HyzmatError> {
        let path = self.map.project_path("/webhooks").await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Create a webhook.
    pub async fn create(&self, webhook: WebhookCreate) -> Result<Webhook, HyzmatError> {
        let path = self.map.project_path("/webhooks").await?;
        self.map.core.json(Call::post(path).json(&webhook)?).await
    }

    /// Change a webhook.
    pub async fn update(&self, id: i64, changes: WebhookUpdate) -> Result<Webhook, HyzmatError> {
        let path = self.path(id, "").await?;
        self.map.core.json(Call::patch(path).json(&changes)?).await
    }

    /// Delete a webhook.
    pub async fn delete(&self, id: i64) -> Result<(), HyzmatError> {
        let path = self.path(id, "").await?;
        self.map.core.empty(Call::delete(path)).await
    }

    /// Send a test `ping` delivery.
    pub async fn test(&self, id: i64) -> Result<(), HyzmatError> {
        let path = self.path(id, "/test").await?;
        self.map.core.empty(Call::post(path)).await
    }

    /// Last 50 deliveries.
    pub async fn deliveries(&self, id: i64) -> Result<Vec<Delivery>, HyzmatError> {
        let path = self.path(id, "/deliveries").await?;
        self.map.core.json(Call::get(path)).await
    }
}

/// Short-lived tokens for viewers.
#[derive(Debug, Clone, Copy)]
pub struct ViewerTokens<'a> {
    map: &'a HyzmatMap,
}

impl ViewerTokens<'_> {
    /// Make a short-lived token for a viewer.
    pub async fn create(&self, request: ViewerTokenRequest) -> Result<ViewerToken, HyzmatError> {
        let call = Call::post("/api/v1/viewer-tokens").json(&request)?;
        self.map.core.json(call).await
    }
}
