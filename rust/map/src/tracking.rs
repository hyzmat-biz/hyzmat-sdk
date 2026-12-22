use hyzmat_core::{Call, HyzmatError, Page, Pager, segment};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Geometry, HyzmatMap, LatLon};

/// Something that moves and reports its position: a car, a courier, a phone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Asset {
    /// `ast_…` id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Your kind of asset.
    pub kind: String,
    /// Your data.
    pub metadata: Value,
    /// Disabled assets cannot send points.
    pub disabled: bool,
    /// Whether a device token was made.
    pub has_token: bool,
    /// Last point received, epoch milliseconds.
    pub last_seen_at: Option<i64>,
    /// RFC 3339 time.
    pub created_at: String,
    /// RFC 3339 time.
    pub updated_at: String,
}

hyzmat_core::params! {
    /// A new asset.
    pub struct AssetCreate {
        required {
            /// Name.
            name: String,
        }
        into {
            /// Your kind of asset.
            kind: String,
            /// Free JSON object, under 8 KB.
            metadata: Value,
        }
    }
}

hyzmat_core::params! {
    /// Changes of an asset. Only what you set changes.
    pub struct AssetUpdate {
        into {
            /// Name.
            name: String,
            /// Your kind of asset.
            kind: String,
            /// Free JSON object, under 8 KB.
            metadata: Value,
        }
        optional {
            /// Disabling cuts the device off at once.
            disabled: bool,
        }
    }
}

hyzmat_core::params! {
    /// Which assets.
    pub struct ListAssets {
        into {
            /// `ast_…` id to start after.
            after: String,
        }
        optional {
            /// Page size, default 100, at most 500.
            limit: u32,
        }
    }
}

/// A new device token. The old one stops working.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeviceToken {
    /// Shown once.
    pub token: String,
    /// The `ast_…` id of the asset.
    pub asset: String,
}

/// A code that links a phone to an asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PairingCode {
    /// 6 digits.
    pub code: String,
    /// Valid until, epoch milliseconds.
    pub expires_at: i64,
}

/// Where an asset was last seen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Position {
    /// `ast_…` id.
    pub asset: String,
    /// Only in the project-wide list.
    pub name: Option<String>,
    /// Time of the fix, epoch milliseconds.
    pub ts: i64,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Metres per second.
    pub speed: Option<f64>,
    /// Degrees.
    pub heading: Option<f64>,
    /// Metres.
    pub accuracy: Option<f64>,
    /// Percent.
    pub battery: Option<i64>,
    /// Extra data of the device.
    pub extra: Option<Value>,
}

hyzmat_core::params! {
    /// Which last positions.
    pub struct ListPositions {
        optional {
            /// `[minLon, minLat, maxLon, maxLat]`.
            bbox: [f64; 4],
        }
    }
}

/// The form of a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum HistoryFormat {
    /// GeoJSON points. The default.
    GeoJson,
    /// Encoded polyline, precision 5.
    Polyline,
    /// CSV text.
    Csv,
    /// GPX text.
    Gpx,
}

hyzmat_core::params! {
    /// Which part of a track.
    pub struct HistoryParams {
        optional {
            /// Epoch milliseconds; default 24 hours before `to`.
            from: i64,
            /// Epoch milliseconds; default now.
            to: i64,
            /// Default GeoJSON.
            format: HistoryFormat,
            /// Simplify for this zoom; first and last point are kept.
            simplify_z: u32,
        }
    }
}

/// What was measured at a point of a track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HistoryProperties {
    /// Time of the fix, epoch milliseconds.
    pub ts: i64,
    /// Metres per second.
    pub speed: Option<f64>,
    /// Degrees.
    pub heading: Option<f64>,
    /// Metres.
    pub accuracy: Option<f64>,
    /// Metres.
    pub altitude: Option<f64>,
    /// Percent.
    pub battery: Option<i64>,
}

/// One point of a track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HistoryFeature {
    /// Always `Feature`.
    pub r#type: String,
    /// The point.
    pub geometry: Geometry,
    /// The measurements.
    pub properties: HistoryProperties,
}

/// A track as GeoJSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HistoryGeoJson {
    /// Always `FeatureCollection`.
    pub r#type: String,
    /// The points.
    pub features: Vec<HistoryFeature>,
}

/// A track as an encoded polyline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HistoryPolyline {
    /// `ast_…` id.
    pub asset: String,
    /// Range start, epoch milliseconds.
    pub from: i64,
    /// Range end, epoch milliseconds.
    pub to: i64,
    /// Number of points.
    pub count: i64,
    /// Precision 5, latitude first.
    pub polyline: String,
    /// Epoch milliseconds of each point.
    pub timestamps: Vec<i64>,
}

/// A track, in the form asked for with [`HistoryParams::format`](HistoryParams::format()).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PositionHistory {
    /// GeoJSON.
    GeoJson(HistoryGeoJson),
    /// Encoded polyline.
    Polyline(HistoryPolyline),
    /// CSV text.
    Csv(String),
    /// GPX text.
    Gpx(String),
}

/// One drive from start to stop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Trip {
    /// `trp_…` id.
    pub id: String,
    /// `ast_…` id.
    pub asset: String,
    /// Epoch milliseconds.
    pub started_at: i64,
    /// Epoch milliseconds; `None` while driving.
    pub ended_at: Option<i64>,
    /// Metres.
    pub distance_m: i64,
    /// Metres per second.
    pub max_speed: f64,
    /// Where it started.
    pub start: Option<LatLon>,
    /// Where it ended.
    pub end: Option<LatLon>,
    /// Encoded line.
    pub polyline: Option<String>,
}

/// A page of trips.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TripPage {
    /// The trips.
    pub items: Vec<Trip>,
    /// Pass as `cursor`.
    pub next: Option<String>,
}

hyzmat_core::params! {
    /// Which trips.
    pub struct ListTrips {
        into {
            /// `ast_…` id.
            asset: String,
            /// `next` of the previous page.
            cursor: String,
        }
        optional {
            /// Started at or after, epoch milliseconds.
            from: i64,
            /// Started at or before, epoch milliseconds.
            to: i64,
            /// Page size.
            limit: u32,
        }
    }
}

hyzmat_core::string_enum! {
    /// What happened.
    pub enum EventType {
        AssetOnline = "asset.online",
        AssetOffline = "asset.offline",
        GeofenceEntered = "geofence.entered",
        GeofenceExited = "geofence.exited",
        GeofenceDwell = "geofence.dwell",
        SpeedExceeded = "speed.exceeded",
        TripStarted = "trip.started",
        TripEnded = "trip.ended",
    }
}

/// Something that happened to an asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Event {
    /// `evt_…` id.
    pub id: String,
    /// What happened.
    pub r#type: EventType,
    /// `ast_…` id.
    pub asset: Option<String>,
    /// Epoch milliseconds.
    pub ts: i64,
    /// Same object as the webhook `data` of this type.
    pub data: Value,
    /// RFC 3339 time.
    pub created_at: String,
}

/// A page of events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventPage {
    /// The events.
    pub items: Vec<Event>,
    /// Pass as `cursor`.
    pub next: Option<String>,
}

hyzmat_core::params! {
    /// Which events.
    pub struct ListEvents {
        into {
            /// Only this type.
            event_type: EventType = "type",
            /// `ast_…` id.
            asset: String,
            /// `next` of the previous page.
            cursor: String,
        }
        optional {
            /// Epoch milliseconds.
            from: i64,
            /// Epoch milliseconds.
            to: i64,
            /// Page size.
            limit: u32,
        }
    }
}

hyzmat_core::params! {
    /// What a geofence watches.
    #[derive(::serde::Deserialize)]
    pub struct GeofenceRules {
        optional {
            /// Speed limit inside, km/h.
            speed_limit_kmh: f64,
            /// Seconds inside before `geofence.dwell`.
            dwell_s: u32,
        }
    }
}

/// An area that reports who enters and leaves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Geofence {
    /// `gfn_…` id.
    pub id: String,
    /// Name.
    pub name: String,
    /// `Polygon` or `MultiPolygon`.
    pub geometry: Geometry,
    /// Rules.
    pub rules: GeofenceRules,
    /// Disabled geofences report nothing.
    pub disabled: bool,
    /// RFC 3339 time.
    pub created_at: String,
    /// RFC 3339 time.
    pub updated_at: String,
}

hyzmat_core::params! {
    /// A new geofence.
    pub struct GeofenceCreate {
        required {
            /// Name.
            name: String,
            /// `Polygon` or `MultiPolygon`.
            geometry: Geometry,
        }
        optional {
            /// Rules.
            rules: GeofenceRules,
            /// Create it switched off.
            disabled: bool,
        }
    }
}

hyzmat_core::params! {
    /// Changes of a geofence. Only what you set changes.
    pub struct GeofenceUpdate {
        into {
            /// Name.
            name: String,
            /// `Polygon` or `MultiPolygon`.
            geometry: Geometry,
        }
        optional {
            /// Rules.
            rules: GeofenceRules,
            /// Switch it off or on.
            disabled: bool,
        }
    }
}

impl HyzmatMap {
    /// Things that move and report their position.
    pub fn assets(&self) -> Assets<'_> {
        Assets { map: self }
    }

    /// Last positions and tracks.
    pub fn positions(&self) -> Positions<'_> {
        Positions { map: self }
    }

    /// Drives from start to stop.
    pub fn trips(&self) -> Trips<'_> {
        Trips { map: self }
    }

    /// What happened to your assets.
    pub fn events(&self) -> Events<'_> {
        Events { map: self }
    }

    /// Areas that report who enters and leaves.
    pub fn geofences(&self) -> Geofences<'_> {
        Geofences { map: self }
    }
}

/// Things that move and report their position.
#[derive(Debug, Clone, Copy)]
pub struct Assets<'a> {
    map: &'a HyzmatMap,
}

impl Assets<'_> {
    async fn path(&self, id: &str, rest: &str) -> Result<String, HyzmatError> {
        self.map
            .project_path(&format!("/assets/{}{rest}", segment(id)))
            .await
    }

    /// One page of assets.
    pub async fn list(&self, params: ListAssets) -> Result<Vec<Asset>, HyzmatError> {
        let path = self.map.project_path("/assets").await?;
        self.map.core.json(Call::get(path).query(&params)?).await
    }

    /// All assets, page by page.
    pub fn iterate(&self, params: ListAssets) -> Pager<Asset> {
        let map = self.map.clone();
        let size = params.limit.unwrap_or(100).clamp(1, 500) as usize;
        Pager::new(params.after.clone(), move |cursor| {
            let map = map.clone();
            let mut params = params.clone();
            params.after = cursor;
            async move {
                let items = map.assets().list(params).await?;
                // A short page is the last one.
                let next = items
                    .last()
                    .filter(|_| items.len() >= size)
                    .map(|asset| asset.id.clone());
                Ok::<_, HyzmatError>(Page { items, next })
            }
        })
    }

    /// Create an asset.
    pub async fn create(&self, asset: AssetCreate) -> Result<Asset, HyzmatError> {
        let path = self.map.project_path("/assets").await?;
        self.map.core.json(Call::post(path).json(&asset)?).await
    }

    /// Get an asset.
    pub async fn get(&self, id: &str) -> Result<Asset, HyzmatError> {
        let path = self.path(id, "").await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Change an asset.
    pub async fn update(&self, id: &str, changes: AssetUpdate) -> Result<Asset, HyzmatError> {
        let path = self.path(id, "").await?;
        self.map.core.json(Call::patch(path).json(&changes)?).await
    }

    /// Delete an asset.
    pub async fn delete(&self, id: &str) -> Result<(), HyzmatError> {
        let path = self.path(id, "").await?;
        self.map.core.empty(Call::delete(path)).await
    }

    /// Make a device token.
    pub async fn device_token(&self, id: &str) -> Result<DeviceToken, HyzmatError> {
        let path = self.path(id, "/device-token").await?;
        self.map.core.json(Call::post(path)).await
    }

    /// Make a 6-digit pairing code.
    pub async fn pairing_code(&self, id: &str) -> Result<PairingCode, HyzmatError> {
        let path = self.path(id, "/pairing-code").await?;
        self.map.core.json(Call::post(path)).await
    }
}

/// Last positions and tracks.
#[derive(Debug, Clone, Copy)]
pub struct Positions<'a> {
    map: &'a HyzmatMap,
}

impl Positions<'_> {
    /// Last position of one asset, `None` when it never sent one.
    pub async fn last(&self, asset: &str) -> Result<Option<Position>, HyzmatError> {
        let rest = format!("/assets/{}/last", segment(asset));
        let path = self.map.project_path(&rest).await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Last position of every asset.
    pub async fn all(&self, params: ListPositions) -> Result<Vec<Position>, HyzmatError> {
        let path = self.map.project_path("/last").await?;
        self.map.core.json(Call::get(path).query(&params)?).await
    }

    /// Track of one asset.
    pub async fn history(
        &self,
        asset: &str,
        params: HistoryParams,
    ) -> Result<PositionHistory, HyzmatError> {
        let rest = format!("/assets/{}/history", segment(asset));
        let path = self.map.project_path(&rest).await?;
        let call = Call::get(path).query(&params)?;
        let core = &self.map.core;
        Ok(match params.format.unwrap_or(HistoryFormat::GeoJson) {
            HistoryFormat::GeoJson => PositionHistory::GeoJson(core.json(call).await?),
            HistoryFormat::Polyline => PositionHistory::Polyline(core.json(call).await?),
            HistoryFormat::Csv => PositionHistory::Csv(core.text(call).await?),
            HistoryFormat::Gpx => PositionHistory::Gpx(core.text(call).await?),
        })
    }
}

/// Drives from start to stop.
#[derive(Debug, Clone, Copy)]
pub struct Trips<'a> {
    map: &'a HyzmatMap,
}

impl Trips<'_> {
    /// One page of trips.
    pub async fn list(&self, params: ListTrips) -> Result<TripPage, HyzmatError> {
        let path = self.map.project_path("/trips").await?;
        self.map.core.json(Call::get(path).query(&params)?).await
    }

    /// All trips of [`list`](Self::list), page by page.
    pub fn iterate(&self, params: ListTrips) -> Pager<Trip> {
        let map = self.map.clone();
        Pager::new(params.cursor.clone(), move |cursor| {
            let map = map.clone();
            let mut params = params.clone();
            params.cursor = cursor;
            async move {
                let page = map.trips().list(params).await?;
                Ok::<_, HyzmatError>(Page {
                    items: page.items,
                    next: page.next,
                })
            }
        })
    }
}

/// What happened to your assets.
#[derive(Debug, Clone, Copy)]
pub struct Events<'a> {
    map: &'a HyzmatMap,
}

impl Events<'_> {
    /// One page of events.
    pub async fn list(&self, params: ListEvents) -> Result<EventPage, HyzmatError> {
        let path = self.map.project_path("/events").await?;
        self.map.core.json(Call::get(path).query(&params)?).await
    }

    /// All events of [`list`](Self::list), page by page.
    pub fn iterate(&self, params: ListEvents) -> Pager<Event> {
        let map = self.map.clone();
        Pager::new(params.cursor.clone(), move |cursor| {
            let map = map.clone();
            let mut params = params.clone();
            params.cursor = cursor;
            async move {
                let page = map.events().list(params).await?;
                Ok::<_, HyzmatError>(Page {
                    items: page.items,
                    next: page.next,
                })
            }
        })
    }
}

/// Areas that report who enters and leaves.
#[derive(Debug, Clone, Copy)]
pub struct Geofences<'a> {
    map: &'a HyzmatMap,
}

impl Geofences<'_> {
    async fn path(&self, id: &str) -> Result<String, HyzmatError> {
        self.map
            .project_path(&format!("/geofences/{}", segment(id)))
            .await
    }

    /// List geofences.
    pub async fn list(&self) -> Result<Vec<Geofence>, HyzmatError> {
        let path = self.map.project_path("/geofences").await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Create a geofence.
    pub async fn create(&self, geofence: GeofenceCreate) -> Result<Geofence, HyzmatError> {
        let path = self.map.project_path("/geofences").await?;
        self.map.core.json(Call::post(path).json(&geofence)?).await
    }

    /// Get a geofence.
    pub async fn get(&self, id: &str) -> Result<Geofence, HyzmatError> {
        let path = self.path(id).await?;
        self.map.core.json(Call::get(path)).await
    }

    /// Change a geofence.
    pub async fn update(&self, id: &str, changes: GeofenceUpdate) -> Result<Geofence, HyzmatError> {
        let path = self.path(id).await?;
        self.map.core.json(Call::patch(path).json(&changes)?).await
    }

    /// Delete a geofence.
    pub async fn delete(&self, id: &str) -> Result<(), HyzmatError> {
        let path = self.path(id).await?;
        self.map.core.empty(Call::delete(path)).await
    }
}
