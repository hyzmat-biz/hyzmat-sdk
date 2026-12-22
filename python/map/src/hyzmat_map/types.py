"""What the Maps API answers and accepts. Every type is a plain `dict` at run time.

Coordinates are WGS84. Arrays, GeoJSON and `lon,lat` strings put longitude first.
Distances are metres, durations seconds, speeds m/s.
"""

from collections.abc import Sequence
from typing import Any, Literal, TypeAlias

from typing_extensions import NotRequired, TypedDict

LonLat: TypeAlias = Sequence[float]
"""`[lon, lat]`, longitude first."""

Lang: TypeAlias = Literal["tk", "ru", "en"]
Profile: TypeAlias = Literal["car", "truck", "foot"]
PlaceKind: TypeAlias = Literal["admin", "place", "street", "water", "poi", "building", "address"]
AreaKind: TypeAlias = Literal["velayat", "city", "etrap", "mikrorayon"]
LayerKind: TypeAlias = Literal["point", "line", "polygon", "mixed"]
ImportFormat: TypeAlias = Literal["geojson", "csv"]
HistoryFormat: TypeAlias = Literal["geojson", "polyline", "csv", "gpx"]
EventType: TypeAlias = Literal[
    "asset.online",
    "asset.offline",
    "geofence.entered",
    "geofence.exited",
    "geofence.dwell",
    "speed.exceeded",
    "trip.started",
    "trip.ended",
]
WebhookEventName: TypeAlias = Literal[
    "asset.created",
    "asset.deleted",
    "asset.online",
    "asset.offline",
    "geofence.entered",
    "geofence.exited",
    "geofence.dwell",
    "speed.exceeded",
    "trip.started",
    "trip.ended",
    "feature.created",
    "feature.updated",
    "feature.deleted",
    "layer.imported",
    "*",
]


class LatLon(TypedDict):
    """A point with named coordinates."""

    lat: float
    lon: float


class Geometry(TypedDict):
    """A GeoJSON geometry, at most 50 000 vertices."""

    type: Literal[
        "Point",
        "MultiPoint",
        "LineString",
        "MultiLineString",
        "Polygon",
        "MultiPolygon",
        "GeometryCollection",
    ]
    coordinates: NotRequired[Sequence[Any]]
    geometries: NotRequired[Sequence[dict[str, Any]]]
    """Only for GeometryCollection."""


class LineString(TypedDict):
    """A GeoJSON line."""

    type: Literal["LineString"]
    coordinates: list[LonLat]


class PolygonGeometry(TypedDict):
    """A GeoJSON Polygon or MultiPolygon, `[lon, lat]`."""

    type: Literal["Polygon", "MultiPolygon"]
    coordinates: Sequence[Any]


# Keys and tiles


class Ping(TypedDict):
    """What a key is."""

    kind: Literal["pk", "sk", "device", "session"]
    project: str | None


class MapToken(TypedDict):
    """A token for map tiles, valid for at least an hour."""

    token: str
    """Add as `t=` to every tile, style, glyph and sprite URL."""
    expires: int
    """Epoch seconds. Add as `e=` next to `t=`."""
    kid: str
    base: str
    """Tile base path on the map host."""
    style_url: str
    """MapLibre style path on the map host."""


# Search


class AdminName(TypedDict):
    """An area around a search result."""

    level: int
    name: str
    id: int
    kind: NotRequired[AreaKind]
    parent_id: NotRequired[int]


class PickupPoint(TypedDict):
    """A good spot to stop a car at a place."""

    id: str
    place: str
    name: NotRequired[str]
    kind: str
    lat: float
    lon: float
    profile_hint: NotRequired[str]
    distance_m: NotRequired[float]


class Place(TypedDict):
    """A search result."""

    id: str
    kind: PlaceKind
    category: str
    group: NotRequired[str]
    name: NotRequired[str]
    housenumber: NotRequired[str]
    street: NotRequired[str]
    label: str
    """Ready-to-show one line."""
    lat: float
    lon: float
    admin: list[AdminName]
    """Areas around the result, smallest first."""
    distance_m: NotRequired[float]
    """Only when `near` was given."""
    alias: NotRequired[str]
    pickup_points: NotRequired[list[PickupPoint]]


class Places(TypedDict):
    """Search results."""

    results: list[Place]
    near_hint: NotRequired[bool]
    """True when giving `near` would help."""


class PopularPlaces(TypedDict):
    """The popular places of a city."""

    results: list[Place]


class NamedDistance(TypedDict):
    """Something near a point."""

    name: str
    distance_m: float


class ReverseParts(TypedDict):
    """The parts of an address."""

    city: str | None
    etrap: str | None
    mikrorayon: str | None
    street: str | None
    house: str | None
    landmark: NamedDistance | None


class Reverse(TypedDict):
    """The address of a point."""

    label: str
    short_label: str
    parts: ReverseParts
    place: Place | None
    street: NamedDistance | None
    admin: list[AdminName]


class AdminArea(TypedDict):
    """A velayat, city, etrap or mikrorayon. Store `id`, not the name."""

    id: int
    level: int
    kind: AreaKind
    parent_id: int | None
    name: str
    name_tk: str
    name_ru: str
    name_en: str
    lat: float
    lng: float
    """Longitude (note: `lng`, not `lon`)."""
    bbox: list[float]
    """`[minLon, minLat, maxLon, maxLat]`."""


class AdminAreas(TypedDict):
    """A list of areas."""

    results: list[AdminArea]


# Routing


class Waypoint(TypedDict):
    """A named stop of a route."""

    name: NotRequired[str]
    lon: float
    lat: float
    dwell_s: NotRequired[int]
    """Stop time, seconds."""


class Step(TypedDict):
    """One instruction of a route."""

    type: Literal["depart", "turn", "continue", "roundabout", "waypoint", "arrive"]
    modifier: NotRequired[
        Literal[
            "straight",
            "slight_right",
            "right",
            "sharp_right",
            "uturn",
            "sharp_left",
            "left",
            "slight_left",
        ]
    ]
    name: str
    ref: NotRequired[str]
    exit: NotRequired[int]
    distance_m: float
    duration_s: float
    location: LonLat
    bearing_before: int
    bearing_after: int
    text: str
    """Instruction in `lang`."""


class LegVia(TypedDict):
    """The stop a leg ends at."""

    name: str | None
    dwell_s: int


class Leg(TypedDict):
    """The part of a route between two stops."""

    distance_m: float
    duration_s: float
    steps: list[Step]
    """Empty unless `steps` was true."""
    via: NotRequired[LegVia]


class RouteAlternative(TypedDict):
    """Another way to the destination."""

    distance_m: float
    duration_s: float
    arrive_at: str
    polyline6: str
    """Encoded polyline, precision 6 (latitude first)."""
    geometry: LineString
    legs: list[Leg]


class TownOnRoute(TypedDict):
    """A town the route passes."""

    name: str
    kind: str
    lon: float
    lat: float
    off_m: float
    at_m: float
    eta_s: float
    eta_at: str


class Route(TypedDict):
    """A driving or walking route."""

    distance_m: float
    duration_s: float
    arrive_at: str
    """Arrival time with the Ashgabat offset (+05:00)."""
    polyline6: str
    """Encoded polyline, precision 6 (latitude first)."""
    geometry: LineString
    legs: list[Leg]
    profile: Profile
    alternatives: list[RouteAlternative]
    towns: list[TownOnRoute]
    depart_at: str
    graph: str


class Eta(TypedDict):
    """Travel time between two points."""

    distance_m: float
    duration_s: float
    cached: bool


class Matrix(TypedDict):
    """Times and distances, `[source][target]`; None when unreachable."""

    durations: list[list[float | None]]
    distances: list[list[int | None]]


class SnappedPoint(TypedDict):
    """A point moved onto the nearest road."""

    lon: float
    lat: float
    distance_m: float
    street: str | None
    ref: str | None
    side: Literal["left", "right"] | None
    bearing: float | None
    pickup_point: NotRequired[PickupPoint]


class SnapResult(TypedDict):
    """The snapped points, in the order of the input."""

    points: list[SnappedPoint | None]
    """None when no road is within `radius_m`."""


class MatchPoint(TypedDict):
    """One GPS fix of a trail."""

    t: int
    """Epoch milliseconds."""
    lon: float
    lat: float
    acc: NotRequired[float]
    """Accuracy, metres."""


class MatchedPoint(TypedDict):
    """A fix placed on a road."""

    index: int
    lon: float
    lat: float
    edge_name: str


class MatchResult(TypedDict):
    """A GPS trail matched to roads."""

    distance_m: float
    duration_s: float
    polyline6: str
    geometry: LineString
    matched: list[MatchedPoint]
    confidence: float
    flags: list[Literal["teleport", "gap", "off_road", "low_confidence"]]


class IsochroneProperties(TypedDict):
    """The time of an isochrone."""

    minutes: int


class MultiPolygon(TypedDict):
    """A GeoJSON MultiPolygon."""

    type: Literal["MultiPolygon"]
    coordinates: list[Any]


class Isochrone(TypedDict):
    """The area reachable within some minutes."""

    type: Literal["Feature"]
    properties: IsochroneProperties
    geometry: MultiPolygon


class Isochrones(TypedDict):
    """Reachable areas as GeoJSON, the largest time first."""

    type: Literal["FeatureCollection"]
    features: list[Isochrone]


# Layers and features


class Layer(TypedDict):
    """A layer of your own map data."""

    id: str
    name: str
    kind: LayerKind
    style: dict[str, Any] | None
    public: bool
    """`pk_` keys may read it."""
    search_fields: list[str]
    feature_count: int
    created_at: str
    updated_at: str


class Feature(TypedDict):
    """A GeoJSON feature of a layer."""

    type: Literal["Feature"]
    id: str
    geometry: Geometry
    properties: dict[str, Any]
    distance_m: NotRequired[float]
    """Only for `near` queries."""


class FeatureInput(TypedDict):
    """A GeoJSON feature to add."""

    type: Literal["Feature"]
    geometry: Geometry
    properties: NotRequired[dict[str, Any]]


class FeatureCollectionInput(TypedDict):
    """Many GeoJSON features to add at once."""

    type: Literal["FeatureCollection"]
    features: Sequence[FeatureInput]


class FeatureCreated(TypedDict):
    """What adding a collection made."""

    created: int
    ids: list[str]


class FeaturePage(TypedDict):
    """One page of features."""

    type: Literal["FeatureCollection"]
    features: list[Feature]
    next: str | None
    """Send as `after`; None on the last page and for `near`."""


class FeatureCollection(TypedDict):
    """A whole layer as GeoJSON."""

    type: Literal["FeatureCollection"]
    features: list[Feature]


class Imported(TypedDict):
    """What an import added."""

    imported: int


# Assets and tracking


class Asset(TypedDict):
    """A thing you track."""

    id: str
    name: str
    kind: str
    metadata: dict[str, Any]
    disabled: bool
    has_token: bool
    last_seen_at: int | None
    """Epoch milliseconds."""
    created_at: str
    updated_at: str


class DeviceToken(TypedDict):
    """The token of a tracked device. Shown once."""

    token: str
    asset: str
    """The `ast_…` id of the asset."""


class PairingCode(TypedDict):
    """A 6-digit code the driver types into the app."""

    code: str
    expires_at: int
    """Epoch milliseconds."""


class Position(TypedDict):
    """Where an asset was."""

    asset: str
    name: NotRequired[str]
    """Only in the project-wide list."""
    ts: int
    """Epoch milliseconds."""
    lat: float
    lon: float
    speed: float | None
    heading: float | None
    accuracy: float | None
    battery: int | None
    extra: dict[str, Any] | None


class PointGeometry(TypedDict):
    """A GeoJSON point."""

    type: Literal["Point"]
    coordinates: LonLat


class HistoryProperties(TypedDict):
    """One fix of a track."""

    ts: int
    speed: float | None
    heading: float | None
    accuracy: float | None
    altitude: float | None
    battery: int | None


class HistoryFeature(TypedDict):
    """One point of a track as GeoJSON."""

    type: Literal["Feature"]
    geometry: PointGeometry
    properties: HistoryProperties


class HistoryGeoJson(TypedDict):
    """A track as GeoJSON (the default format)."""

    type: Literal["FeatureCollection"]
    features: list[HistoryFeature]


HistoryPolyline = TypedDict(
    "HistoryPolyline",
    {
        "asset": str,
        "from": int,  # Range start, epoch milliseconds.
        "to": int,  # Range end, epoch milliseconds.
        "count": int,
        "polyline": str,  # Encoded polyline, precision 5 (latitude first).
        "timestamps": list[int],
    },
)
"""A track as an encoded polyline (`format="polyline"`)."""


class Trip(TypedDict):
    """One drive of an asset."""

    id: str
    asset: str
    started_at: int
    ended_at: int | None
    """None while driving."""
    distance_m: int
    max_speed: float
    start: LatLon | None
    end: LatLon | None
    polyline: str | None


class TripPage(TypedDict):
    """One page of trips."""

    items: list[Trip]
    next: str | None
    """Send as `cursor`."""


class Event(TypedDict):
    """Something that happened to an asset."""

    id: str
    type: EventType
    asset: str | None
    ts: int
    data: dict[str, Any]
    """The same object as the webhook `data` of this type."""
    created_at: str


class EventPage(TypedDict):
    """One page of events."""

    items: list[Event]
    next: str | None
    """Send as `cursor`."""


# Geofences


class GeofenceRules(TypedDict):
    """When a geofence raises events."""

    speed_limit_kmh: NotRequired[float]
    dwell_s: NotRequired[int]
    """Seconds inside before `geofence.dwell`."""


class Geofence(TypedDict):
    """An area that raises events."""

    id: str
    name: str
    geometry: PolygonGeometry
    rules: GeofenceRules
    disabled: bool
    created_at: str
    updated_at: str


# Webhooks


class Webhook(TypedDict):
    """A webhook of the project."""

    id: int
    url: str
    secret: str
    """`whsec_…`; signs deliveries. Keep it on your server."""
    events: list[WebhookEventName]
    """`["*"]` means every event."""
    active: bool
    created_at: str
    project_id: int | None


class Delivery(TypedDict):
    """One attempt to reach a webhook."""

    id: int
    event: str
    status: Literal["pending", "ok", "failed"]
    attempts: int
    last_status: int | None
    last_error: str
    created_at: str
    delivered_at: str | None


# Usage


class DayUsage(TypedDict):
    """Usage of one day."""

    day: str
    points: int
    tile_tokens: int
    api_calls: int


class UsageTotals(TypedDict):
    """Sums of a period."""

    points: int
    tile_tokens: int
    api_calls: int


class UsageLimits(TypedDict):
    """The limits of the plan; 0 means unlimited."""

    max_points_per_sec: int
    max_devices: int
    max_viewers: int
    max_map_tokens_per_min: int


Usage = TypedDict(
    "Usage",
    {
        "from": str,
        "to": str,
        "items": list[DayUsage],
        "totals": UsageTotals,
        "limits": UsageLimits,
    },
)
"""Daily usage of a project. Read the first day with `usage["from"]`."""


class AssetCounts(TypedDict):
    """Assets by state."""

    total: int
    online: int
    idle: int
    offline: int
    disabled: int


class KeyCounts(TypedDict):
    """API keys by use."""

    active: int
    used_7d: int
    never_used: int


class DayCount(TypedDict):
    """Events of one day."""

    day: str
    count: int


class TypeCount(TypedDict):
    """Events of one type."""

    type: str
    count: int


class TopAsset(TypedDict):
    """An asset with many events."""

    id: str
    name: str
    events: int
    last_seen_at: int | None


class GeofenceCounts(TypedDict):
    """Events of one geofence."""

    id: str
    name: str
    entered: int
    exited: int
    dwell: int


class ProjectStats(TypedDict):
    """Dashboard numbers of a project."""

    assets: AssetCounts
    keys: KeyCounts
    usage_per_day: list[DayUsage]
    events_per_day: list[DayCount]
    events_by_type: list[TypeCount]
    top_assets: list[TopAsset]
    geofences: list[GeofenceCounts]


class AssetScope(TypedDict):
    """A viewer that sees some assets."""

    assets: list[str]


class BboxScope(TypedDict):
    """A viewer that sees one rectangle."""

    bbox: list[float]


class ViewerToken(TypedDict):
    """A short-lived token for a browser that watches the live map."""

    token: str
    expires: int
    """Epoch seconds."""
    project: str
    scope: Literal["all"] | AssetScope | BboxScope


# Webhook events


class AssetCreatedData(TypedDict):
    """`asset.created`."""

    project: str
    asset: str
    name: str


class AssetDeletedData(TypedDict):
    """`asset.deleted`."""

    project: str
    asset: str


class AssetOnlineData(TypedDict):
    """`asset.online`."""

    project: str
    asset: str
    ts: int


class AssetOfflineData(TypedDict):
    """`asset.offline`."""

    project: str
    asset: str
    ts: int
    last_seen: int


class GeofenceEnteredData(TypedDict):
    """`geofence.entered`."""

    project: str
    asset: str
    ts: int
    geofence: str
    name: str


class GeofenceStayData(TypedDict):
    """`geofence.exited` and `geofence.dwell`."""

    project: str
    asset: str
    ts: int
    geofence: str
    name: str
    dwell_ms: int


class SpeedData(TypedDict):
    """`speed.exceeded`."""

    project: str
    asset: str
    ts: int
    speed: float
    limit: float


class TripStartedData(TypedDict):
    """`trip.started`."""

    project: str
    asset: str
    ts: int
    trip: str
    started_at: int
    lat: float
    lon: float


class TripEndedData(TypedDict):
    """`trip.ended`."""

    project: str
    asset: str
    ts: int
    trip: str
    started_at: int
    ended_at: int
    distance_m: int
    max_speed: float
    end: LatLon


class FeaturesCreatedData(TypedDict):
    """`feature.created`."""

    project: str
    layer: str
    count: int
    ids: list[str]


class FeatureChangedData(TypedDict):
    """`feature.updated` and `feature.deleted`."""

    project: str
    layer: str
    id: str


class LayerImportedData(TypedDict):
    """`layer.imported`."""

    project: str
    layer: str
    count: int


class PingData(TypedDict):
    """The test delivery carries nothing."""


class AssetCreatedEvent(TypedDict):
    """An asset was created."""

    event: Literal["asset.created"]
    at: str
    data: AssetCreatedData


class AssetDeletedEvent(TypedDict):
    """An asset was deleted."""

    event: Literal["asset.deleted"]
    at: str
    data: AssetDeletedData


class AssetOnlineEvent(TypedDict):
    """An asset came online."""

    event: Literal["asset.online"]
    at: str
    data: AssetOnlineData


class AssetOfflineEvent(TypedDict):
    """An asset went offline."""

    event: Literal["asset.offline"]
    at: str
    data: AssetOfflineData


class GeofenceEnteredEvent(TypedDict):
    """An asset entered a geofence."""

    event: Literal["geofence.entered"]
    at: str
    data: GeofenceEnteredData


class GeofenceStayEvent(TypedDict):
    """An asset left a geofence, or stayed in it."""

    event: Literal["geofence.exited", "geofence.dwell"]
    at: str
    data: GeofenceStayData


class SpeedExceededEvent(TypedDict):
    """An asset drove too fast."""

    event: Literal["speed.exceeded"]
    at: str
    data: SpeedData


class TripStartedEvent(TypedDict):
    """A trip started."""

    event: Literal["trip.started"]
    at: str
    data: TripStartedData


class TripEndedEvent(TypedDict):
    """A trip ended."""

    event: Literal["trip.ended"]
    at: str
    data: TripEndedData


class FeaturesCreatedEvent(TypedDict):
    """Features were added."""

    event: Literal["feature.created"]
    at: str
    data: FeaturesCreatedData


class FeatureChangedEvent(TypedDict):
    """A feature was changed or deleted."""

    event: Literal["feature.updated", "feature.deleted"]
    at: str
    data: FeatureChangedData


class LayerImportedEvent(TypedDict):
    """A file was imported into a layer."""

    event: Literal["layer.imported"]
    at: str
    data: LayerImportedData


class PingEvent(TypedDict):
    """The delivery of `webhooks.test`."""

    event: Literal["ping"]
    at: str
    data: PingData


WebhookEvent: TypeAlias = (
    AssetCreatedEvent
    | AssetDeletedEvent
    | AssetOnlineEvent
    | AssetOfflineEvent
    | GeofenceEnteredEvent
    | GeofenceStayEvent
    | SpeedExceededEvent
    | TripStartedEvent
    | TripEndedEvent
    | FeaturesCreatedEvent
    | FeatureChangedEvent
    | LayerImportedEvent
    | PingEvent
)
"""What Hyzmat posts to your webhook. Branch on `event["event"]`."""
