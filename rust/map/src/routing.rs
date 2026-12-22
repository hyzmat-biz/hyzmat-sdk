use hyzmat_core::{Call, HyzmatError};
use serde::{Deserialize, Serialize};

use crate::{Geometry, HyzmatMap, Lang, LineString, LonLat, PickupPoint, Profile, Time};

hyzmat_core::string_enum! {
    /// What to do at a step.
    pub enum StepType {
        Depart = "depart",
        Turn = "turn",
        Continue = "continue",
        Roundabout = "roundabout",
        Waypoint = "waypoint",
        Arrive = "arrive",
    }
}

hyzmat_core::string_enum! {
    /// Which way to turn.
    pub enum StepModifier {
        Straight = "straight",
        SlightRight = "slight_right",
        Right = "right",
        SharpRight = "sharp_right",
        Uturn = "uturn",
        SharpLeft = "sharp_left",
        Left = "left",
        SlightLeft = "slight_left",
    }
}

hyzmat_core::string_enum! {
    /// Side of a street.
    pub enum Side {
        Left = "left",
        Right = "right",
    }
}

hyzmat_core::string_enum! {
    /// Something to know about a matched trail.
    pub enum MatchFlag {
        Teleport = "teleport",
        Gap = "gap",
        OffRoad = "off_road",
        LowConfidence = "low_confidence",
    }
}

hyzmat_core::params! {
    /// A named stop on the way.
    pub struct Waypoint {
        required {
            /// Longitude.
            lon: f64,
            /// Latitude.
            lat: f64,
        }
        into {
            /// Name.
            name: String,
        }
        optional {
            /// Stop time in seconds.
            dwell_s: u32,
        }
    }
}

hyzmat_core::params! {
    /// A route to compute.
    pub struct RouteRequest {
        required {
            /// Start, stops, destination. Together with `via` at most 25.
            waypoints: Vec<LonLat>,
        }
        into {
            /// Departure; default now.
            depart_at: Time,
        }
        optional {
            /// Travel profile.
            profile: Profile,
            /// Other routes to offer; only from A to B.
            alternatives: u32,
            /// Include turn-by-turn steps.
            steps: bool,
            /// Language of names and texts.
            lang: Lang,
            /// Named stops, inserted before the last waypoint.
            via: Vec<Waypoint>,
        }
    }
}

/// One instruction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Step {
    /// What to do.
    pub r#type: StepType,
    /// Which way.
    pub modifier: Option<StepModifier>,
    /// Street name; empty when the road has none.
    pub name: String,
    /// Road number.
    pub r#ref: Option<String>,
    /// Roundabout exit number.
    pub exit: Option<i64>,
    /// Metres.
    pub distance_m: f64,
    /// Seconds.
    pub duration_s: f64,
    /// Where, `[lon, lat]`.
    pub location: LonLat,
    /// Heading before, degrees.
    pub bearing_before: i64,
    /// Heading after, degrees.
    pub bearing_after: i64,
    /// Instruction in `lang`.
    pub text: String,
}

/// The stop at the end of a leg.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Via {
    /// Name.
    pub name: Option<String>,
    /// Stop time in seconds.
    pub dwell_s: i64,
}

/// The way from one stop to the next.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Leg {
    /// Metres.
    pub distance_m: f64,
    /// Seconds, including the stop.
    pub duration_s: f64,
    /// Empty unless `steps` was true.
    pub steps: Vec<Step>,
    /// The stop.
    pub via: Option<Via>,
}

/// Another way to the destination.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RouteAlternative {
    /// Metres.
    pub distance_m: f64,
    /// Seconds.
    pub duration_s: f64,
    /// Arrival time.
    pub arrive_at: String,
    /// Encoded polyline, precision 6 (latitude first).
    pub polyline6: String,
    /// The line.
    pub geometry: LineString,
    /// Legs.
    pub legs: Vec<Leg>,
}

/// A town the route passes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TownOnRoute {
    /// Name.
    pub name: String,
    /// Kind.
    pub kind: String,
    /// Longitude.
    pub lon: f64,
    /// Latitude.
    pub lat: f64,
    /// Metres from the route.
    pub off_m: f64,
    /// Metres from the start.
    pub at_m: f64,
    /// Seconds from departure.
    pub eta_s: f64,
    /// Time of passing.
    pub eta_at: String,
}

/// A computed route.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Route {
    /// Metres.
    pub distance_m: f64,
    /// Seconds.
    pub duration_s: f64,
    /// Arrival time, Ashgabat offset (+05:00).
    pub arrive_at: String,
    /// Encoded polyline, precision 6 (latitude first).
    pub polyline6: String,
    /// The line.
    pub geometry: LineString,
    /// Legs.
    pub legs: Vec<Leg>,
    /// Travel profile.
    pub profile: Profile,
    /// Other routes.
    pub alternatives: Vec<RouteAlternative>,
    /// Towns on the way.
    pub towns: Vec<TownOnRoute>,
    /// Departure.
    pub depart_at: String,
    /// Road graph version.
    pub graph: String,
}

hyzmat_core::params! {
    /// Two points, longitude first.
    pub struct EtaParams {
        required {
            /// Start, `[lon, lat]`.
            from: LonLat,
            /// Destination, `[lon, lat]`.
            to: LonLat,
        }
        into {
            /// RFC 3339, or digits for epoch milliseconds.
            depart_at: String,
        }
        optional {
            /// Travel profile.
            profile: Profile,
        }
    }
}

/// Travel time and distance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Eta {
    /// Metres.
    pub distance_m: f64,
    /// Seconds.
    pub duration_s: f64,
    /// Answered from the cache.
    pub cached: bool,
}

hyzmat_core::params! {
    /// Many starts and destinations.
    pub struct MatrixRequest {
        required {
            /// Starts.
            sources: Vec<LonLat>,
            /// Destinations.
            targets: Vec<LonLat>,
        }
        into {
            /// Departure; default now.
            depart_at: Time,
        }
        optional {
            /// Travel profile.
            profile: Profile,
        }
    }
}

/// Times and distances, `[source][target]`. `None` when unreachable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Matrix {
    /// Seconds.
    pub durations: Vec<Vec<Option<f64>>>,
    /// Whole metres.
    pub distances: Vec<Vec<Option<i64>>>,
}

hyzmat_core::params! {
    /// Points to move onto the road.
    pub struct SnapRequest {
        required {
            /// The points.
            points: Vec<LonLat>,
        }
        optional {
            /// Travel profile.
            profile: Profile,
            /// How far a road may be, metres.
            radius_m: f64,
            /// A pickup point within 60 m wins.
            prefer_pickup: bool,
            /// Language of names and texts.
            lang: Lang,
        }
    }
}

/// A point on a road.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SnappedPoint {
    /// Longitude.
    pub lon: f64,
    /// Latitude.
    pub lat: f64,
    /// Metres moved.
    pub distance_m: f64,
    /// Street name; empty when the road has none.
    pub street: Option<String>,
    /// Road number.
    pub r#ref: Option<String>,
    /// Side of the street the input point is on.
    pub side: Option<Side>,
    /// Street bearing, degrees.
    pub bearing: Option<f64>,
    /// The pickup point that won.
    pub pickup_point: Option<PickupPoint>,
}

/// Snapped points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SnapResult {
    /// In the order of the input; `None` when no road is near enough.
    pub points: Vec<Option<SnappedPoint>>,
}

/// One GPS fix of a trail.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct MatchPoint {
    /// Time of the fix, epoch milliseconds.
    pub t: i64,
    /// Longitude.
    pub lon: f64,
    /// Latitude.
    pub lat: f64,
    /// Accuracy in metres.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acc: Option<f64>,
}

impl MatchPoint {
    /// A fix at time `t` (epoch milliseconds). Longitude first.
    pub fn new(t: i64, lon: f64, lat: f64) -> Self {
        Self {
            t,
            lon,
            lat,
            acc: None,
        }
    }

    /// Accuracy in metres.
    pub fn acc(mut self, metres: f64) -> Self {
        self.acc = Some(metres);
        self
    }
}

hyzmat_core::params! {
    /// A GPS trail to match to roads.
    pub struct MatchRequest {
        required {
            /// In time order.
            points: Vec<MatchPoint>,
        }
        optional {
            /// Travel profile.
            profile: Profile,
            /// Language of names and texts.
            lang: Lang,
        }
    }
}

/// Where one fix lies on the road.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MatchedPoint {
    /// Index in the request.
    pub index: i64,
    /// Longitude.
    pub lon: f64,
    /// Latitude.
    pub lat: f64,
    /// Street name.
    pub edge_name: String,
}

/// A trail matched to roads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MatchResult {
    /// Metres.
    pub distance_m: f64,
    /// Time span of the trail in seconds.
    pub duration_s: f64,
    /// Encoded polyline, precision 6.
    pub polyline6: String,
    /// The line.
    pub geometry: LineString,
    /// The fixes on the road.
    pub matched: Vec<MatchedPoint>,
    /// From 0 to 1.
    pub confidence: f64,
    /// Things to know.
    pub flags: Vec<MatchFlag>,
}

hyzmat_core::params! {
    /// What can be reached from a point.
    pub struct IsochroneRequest {
        required {
            /// The start, `[lon, lat]`.
            center: LonLat,
        }
        into {
            /// Departure; default now.
            depart_at: Time,
        }
        optional {
            /// Travel profile.
            profile: Profile,
            /// The limits in minutes.
            minutes: Vec<u32>,
        }
    }
}

/// The properties of one area.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IsochroneProperties {
    /// The limit in minutes.
    pub minutes: i64,
}

/// The area reachable within some minutes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Isochrone {
    /// Always `Feature`.
    pub r#type: String,
    /// The limit.
    pub properties: IsochroneProperties,
    /// A `MultiPolygon`.
    pub geometry: Geometry,
}

/// A GeoJSON `FeatureCollection` of reachable areas, largest time first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Isochrones {
    /// Always `FeatureCollection`.
    pub r#type: String,
    /// The areas.
    pub features: Vec<Isochrone>,
}

impl HyzmatMap {
    /// Driving or walking route.
    pub async fn route(&self, request: RouteRequest) -> Result<Route, HyzmatError> {
        let call = Call::post("/api/v1/route").json(&request)?;
        self.core.json(call).await
    }

    /// Travel time between two points.
    pub async fn eta(&self, params: EtaParams) -> Result<Eta, HyzmatError> {
        let call = Call::get("/api/v1/eta").query(&params)?;
        self.core.json(call).await
    }

    /// Times and distances between many points.
    pub async fn matrix(&self, request: MatrixRequest) -> Result<Matrix, HyzmatError> {
        let call = Call::post("/api/v1/matrix").json(&request)?;
        self.core.json(call).await
    }

    /// Move points onto the nearest road.
    pub async fn snap(&self, request: SnapRequest) -> Result<SnapResult, HyzmatError> {
        let call = Call::post("/api/v1/snap").json(&request)?;
        self.core.json(call).await
    }

    /// Match a GPS trail to roads. The API calls it `match`, a reserved word in Rust.
    pub async fn match_trace(&self, request: MatchRequest) -> Result<MatchResult, HyzmatError> {
        let call = Call::post("/api/v1/match").json(&request)?;
        self.core.json(call).await
    }

    /// Areas reachable within some minutes.
    pub async fn isochrone(&self, request: IsochroneRequest) -> Result<Isochrones, HyzmatError> {
        let call = Call::post("/api/v1/isochrone").json(&request)?;
        self.core.json(call).await
    }
}
