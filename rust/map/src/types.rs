use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `[lon, lat]`, WGS84 degrees. Longitude first.
pub type LonLat = [f64; 2];

/// A point with named fields.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LatLon {
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
}

impl LatLon {
    /// Latitude first, then longitude.
    pub fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }
}

/// `lat,lon`, as the `near` parameter of geocoding wants it.
impl From<LatLon> for String {
    fn from(point: LatLon) -> Self {
        format!("{},{}", point.lat, point.lon)
    }
}

hyzmat_core::string_enum! {
    /// Language of names and texts.
    pub enum Lang {
        Tk = "tk",
        Ru = "ru",
        En = "en",
    }
}

hyzmat_core::string_enum! {
    /// How someone travels.
    pub enum Profile {
        Car = "car",
        Truck = "truck",
        Foot = "foot",
    }
}

/// A moment in a request: RFC 3339 text or epoch milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Time {
    /// For example `2026-12-22T09:00:00+05:00`.
    Rfc3339(String),
    /// Milliseconds since 1970.
    EpochMs(i64),
}

impl From<&str> for Time {
    fn from(value: &str) -> Self {
        Self::Rfc3339(value.to_owned())
    }
}

impl From<String> for Time {
    fn from(value: String) -> Self {
        Self::Rfc3339(value)
    }
}

impl From<i64> for Time {
    fn from(value: i64) -> Self {
        Self::EpochMs(value)
    }
}

hyzmat_core::string_enum! {
    /// The kind of a GeoJSON geometry.
    pub enum GeometryType {
        Point = "Point",
        MultiPoint = "MultiPoint",
        LineString = "LineString",
        MultiLineString = "MultiLineString",
        Polygon = "Polygon",
        MultiPolygon = "MultiPolygon",
        GeometryCollection = "GeometryCollection",
    }
}

/// A GeoJSON geometry, at most 50 000 vertices, `[lon, lat]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Geometry {
    /// The kind.
    pub r#type: GeometryType,
    /// GeoJSON coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<Value>,
    /// Only for a `GeometryCollection`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geometries: Option<Vec<Geometry>>,
}

impl Geometry {
    fn with(r#type: GeometryType, coordinates: Value) -> Self {
        Self {
            r#type,
            coordinates: Some(coordinates),
            geometries: None,
        }
    }

    /// A point. Longitude first.
    pub fn point(lon: f64, lat: f64) -> Self {
        Self::with(GeometryType::Point, serde_json::json!([lon, lat]))
    }

    /// A line through these points.
    pub fn line_string(points: &[LonLat]) -> Self {
        Self::with(GeometryType::LineString, serde_json::json!(points))
    }

    /// A polygon: the outer ring first, then holes. A ring ends with its first point.
    pub fn polygon(rings: &[Vec<LonLat>]) -> Self {
        Self::with(GeometryType::Polygon, serde_json::json!(rings))
    }

    /// Several polygons.
    pub fn multi_polygon(polygons: &[Vec<Vec<LonLat>>]) -> Self {
        Self::with(GeometryType::MultiPolygon, serde_json::json!(polygons))
    }
}

impl From<Geometry> for Value {
    fn from(geometry: Geometry) -> Self {
        serde_json::to_value(geometry).unwrap_or_default()
    }
}

/// The GeoJSON text, as the `within` query parameter wants it.
impl From<Geometry> for String {
    fn from(geometry: Geometry) -> Self {
        Value::from(geometry).to_string()
    }
}

/// A GeoJSON `LineString`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LineString {
    /// Always `LineString`.
    pub r#type: String,
    /// The points, `[lon, lat]`.
    pub coordinates: Vec<LonLat>,
}
