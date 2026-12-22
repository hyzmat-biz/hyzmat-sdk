from __future__ import annotations

import builtins
import json
import os
from asyncio import Lock
from collections.abc import AsyncIterator, Sequence
from types import TracebackType
from typing import Any, Literal

import httpx
from hyzmat_core import AsyncCore, HyzmatError, Settings, compact, seg

from ._version import __version__
from .types import (
    AdminAreas,
    Asset,
    Delivery,
    DeviceToken,
    Eta,
    Event,
    EventPage,
    EventType,
    Feature,
    FeatureCollection,
    FeatureCollectionInput,
    FeatureCreated,
    FeatureInput,
    FeaturePage,
    Geofence,
    GeofenceRules,
    Geometry,
    HistoryFormat,
    HistoryGeoJson,
    HistoryPolyline,
    Imported,
    ImportFormat,
    Isochrones,
    Lang,
    Layer,
    LayerKind,
    LonLat,
    MapToken,
    MatchPoint,
    MatchResult,
    Matrix,
    PairingCode,
    Ping,
    Places,
    PolygonGeometry,
    PopularPlaces,
    Position,
    Profile,
    ProjectStats,
    Reverse,
    Route,
    SnapResult,
    Trip,
    TripPage,
    Usage,
    ViewerToken,
    Waypoint,
    Webhook,
    WebhookEventName,
)

BASE_URL = "https://map.hyzmat.biz"


class AsyncProject:
    """Finds the project of the key: the `project` option, else one `ping`, remembered."""

    def __init__(self, core: AsyncCore, project: str | None) -> None:
        self._core = core
        self._id = project
        self._lock = Lock()

    async def path(self, rest: str) -> str:
        if self._id is None:
            async with self._lock:
                if self._id is None:
                    ping: Ping = await self._core.call("GET", "/api/v1/ping")
                    if not ping.get("project"):
                        raise HyzmatError(
                            0,
                            "project_required",
                            "This key has no project: pass project=... or set HYZMAT_MAP_PROJECT.",
                        )
                    self._id = ping["project"]
        return f"/api/v1/projects/{seg(self._id or '')}{rest}"


class AsyncResource:
    def __init__(self, core: AsyncCore, project: AsyncProject) -> None:
        self._core = core
        self._project = project


class AsyncPlacesResource(AsyncResource):
    """Popular places, and which search result your user picked."""

    async def popular(
        self, *, city: str, limit: int | None = None, lang: Lang | None = None
    ) -> PopularPlaces:
        """Popular places of a city. `city` is its name in any language."""
        return await self._core.call(
            "GET", "/api/v1/places/popular", query={"city": city, "limit": limit, "lang": lang}
        )

    async def select(self, *, id: str) -> None:
        """Tell us which result the user picked, so popular places improve."""
        await self._core.call("POST", "/api/v1/geocode/select", body={"id": id})


class AsyncAreas(AsyncResource):
    """Velayats, cities, etraps and mikrorayons."""

    async def list(
        self, *, level: int | None = None, parent: int | None = None, lang: Lang | None = None
    ) -> AdminAreas:
        """List velayats, cities, etraps and mikrorayons, sorted by level, then name."""
        return await self._core.call(
            "GET", "/api/v1/admin", query={"level": level, "parent": parent, "lang": lang}
        )

    async def geometry(self, id: int, *, simplify: float | None = None) -> PolygonGeometry:
        """Boundary of one area. `simplify` is in degrees; 0.001 is about 100 m."""
        return await self._core.call(
            "GET", f"/api/v1/admin/{seg(id)}/geometry", query={"simplify": simplify}
        )


class AsyncLayers(AsyncResource):
    """Layers of your own map data."""

    async def list(self) -> builtins.list[Layer]:
        """List layers, ordered by name."""
        return await self._core.call("GET", await self._project.path("/layers"))

    async def create(
        self,
        *,
        name: str,
        kind: LayerKind,
        style: dict[str, Any] | None = None,
        public: bool | None = None,
        search_fields: Sequence[str] | None = None,
    ) -> Layer:
        """Create a layer. `public` layers can be read by `pk_` keys."""
        return await self._core.call(
            "POST",
            await self._project.path("/layers"),
            body=compact(
                {
                    "name": name,
                    "kind": kind,
                    "style": style,
                    "public": public,
                    "search_fields": search_fields,
                }
            ),
        )

    async def get(self, id: str) -> Layer:
        """Get a layer."""
        return await self._core.call("GET", await self._project.path(f"/layers/{seg(id)}"))

    async def update(
        self,
        id: str,
        *,
        name: str | None = None,
        style: dict[str, Any] | None = None,
        public: bool | None = None,
        search_fields: Sequence[str] | None = None,
    ) -> Layer:
        """Change a layer: send only what changes. Its `kind` cannot change."""
        return await self._core.call(
            "PATCH",
            await self._project.path(f"/layers/{seg(id)}"),
            body=compact(
                {"name": name, "style": style, "public": public, "search_fields": search_fields}
            ),
        )

    async def delete(self, id: str) -> None:
        """Delete a layer and its features."""
        await self._core.call("DELETE", await self._project.path(f"/layers/{seg(id)}"))


class AsyncFeatures(AsyncResource):
    """The GeoJSON features of a layer. The first argument is the layer id."""

    async def list(
        self,
        layer: str,
        *,
        bbox: str | None = None,
        near: str | None = None,
        radius: float | None = None,
        within: str | None = None,
        q: str | None = None,
        limit: int | None = None,
        after: str | None = None,
        simplify_z: int | None = None,
    ) -> FeaturePage:
        """List or search features, one page.

        Use at most one of `bbox` (`"minLon,minLat,maxLon,maxLat"`), `near` (`"lon,lat"`, with
        `radius` in metres) and `within` (a GeoJSON polygon as a string).
        """
        return await self._core.call(
            "GET",
            await self._project.path(f"/layers/{seg(layer)}/features"),
            query={
                "bbox": bbox,
                "near": near,
                "radius": radius,
                "within": within,
                "q": q,
                "limit": limit,
                "after": after,
                "simplify_z": simplify_z,
            },
        )

    async def iterate(
        self,
        layer: str,
        *,
        bbox: str | None = None,
        near: str | None = None,
        radius: float | None = None,
        within: str | None = None,
        q: str | None = None,
        limit: int | None = None,
        after: str | None = None,
        simplify_z: int | None = None,
    ) -> AsyncIterator[Feature]:
        """Every feature of all pages. `limit` is the page size."""
        while True:
            page = await self.list(
                layer,
                bbox=bbox,
                near=near,
                radius=radius,
                within=within,
                q=q,
                limit=limit,
                after=after,
                simplify_z=simplify_z,
            )
            for feature in page["features"]:
                yield feature
            after = page.get("next")
            if not after:
                return

    async def create(
        self, layer: str, data: FeatureInput | FeatureCollectionInput
    ) -> Feature | FeatureCreated:
        """Add one feature or a collection, all or nothing.

        One feature answers with the `Feature`, a collection with `FeatureCreated`.
        """
        return await self._core.call(
            "POST", await self._project.path(f"/layers/{seg(layer)}/features"), body=data
        )

    async def query(
        self,
        layer: str,
        *,
        bbox: str | Sequence[float] | None = None,
        near: str | LonLat | None = None,
        radius: float | None = None,
        within: dict[str, Any] | PolygonGeometry | None = None,
        q: str | None = None,
        limit: int | None = None,
        after: str | None = None,
        simplify_z: int | None = None,
    ) -> FeaturePage:
        """Search features with a JSON body; use it for big `within` polygons."""
        return await self._core.call(
            "POST",
            await self._project.path(f"/layers/{seg(layer)}/features/query"),
            body=compact(
                {
                    "bbox": bbox,
                    "near": near,
                    "radius": radius,
                    "within": within,
                    "q": q,
                    "limit": limit,
                    "after": after,
                    "simplify_z": simplify_z,
                }
            ),
        )

    async def get(self, layer: str, id: str) -> Feature:
        """Get a feature."""
        return await self._core.call(
            "GET", await self._project.path(f"/layers/{seg(layer)}/features/{seg(id)}")
        )

    async def replace(
        self, layer: str, id: str, *, geometry: Geometry, properties: dict[str, Any] | None = None
    ) -> Feature:
        """Replace a feature."""
        return await self._core.call(
            "PUT",
            await self._project.path(f"/layers/{seg(layer)}/features/{seg(id)}"),
            body=compact({"geometry": geometry, "properties": properties}),
        )

    async def update(
        self,
        layer: str,
        id: str,
        *,
        geometry: Geometry | None = None,
        properties: dict[str, Any] | None = None,
    ) -> Feature:
        """Change a feature. `properties` are merged key by key; a None value removes the key."""
        return await self._core.call(
            "PATCH",
            await self._project.path(f"/layers/{seg(layer)}/features/{seg(id)}"),
            body=compact({"geometry": geometry, "properties": properties}),
        )

    async def delete(self, layer: str, id: str) -> None:
        """Delete a feature."""
        await self._core.call(
            "DELETE", await self._project.path(f"/layers/{seg(layer)}/features/{seg(id)}")
        )

    async def import_data(
        self,
        layer: str,
        data: FeatureInput | FeatureCollectionInput | str | bytes,
        *,
        format: ImportFormat | None = None,
    ) -> Imported:
        """Import GeoJSON or CSV: at most 128 MB and 500 000 features; one bad row imports nothing.

        `data` is a GeoJSON `dict`, or the content of a file as `str` or `bytes`. Without
        `format`, text that does not start with `{` is read as CSV (it needs `lat` and `lon`
        columns).
        """
        if isinstance(data, str):
            content = data.encode()
        elif isinstance(data, bytes):
            content = data
        else:
            content = json.dumps(data, ensure_ascii=False, separators=(",", ":")).encode()
        start = content[:64].removeprefix(b"\xef\xbb\xbf").lstrip()
        csv = format == "csv" or (format is None and not start.startswith(b"{"))
        return await self._core.call(
            "POST",
            await self._project.path(f"/layers/{seg(layer)}/import"),
            query={"format": format},
            content=content,
            headers={"Content-Type": "text/csv" if csv else "application/geo+json"},
        )

    async def export(self, layer: str) -> FeatureCollection:
        """Download a whole layer as GeoJSON."""
        return await self._core.call(
            "GET", await self._project.path(f"/layers/{seg(layer)}/export")
        )


class AsyncAssets(AsyncResource):
    """The things you track."""

    async def list(
        self, *, limit: int | None = None, after: str | None = None
    ) -> builtins.list[Asset]:
        """List assets, one page. Pass the last id as `after` for the next page."""
        return await self._core.call(
            "GET", await self._project.path("/assets"), query={"limit": limit, "after": after}
        )

    async def iterate(
        self, *, limit: int | None = None, after: str | None = None
    ) -> AsyncIterator[Asset]:
        """Every asset of all pages. `limit` is the page size."""
        while True:
            page = await self.list(limit=limit, after=after)
            for asset in page:
                yield asset
            if not page or page[-1]["id"] == after:
                return
            after = page[-1]["id"]

    async def create(
        self, *, name: str, kind: str | None = None, metadata: dict[str, Any] | None = None
    ) -> Asset:
        """Create an asset."""
        return await self._core.call(
            "POST",
            await self._project.path("/assets"),
            body=compact({"name": name, "kind": kind, "metadata": metadata}),
        )

    async def get(self, id: str) -> Asset:
        """Get an asset."""
        return await self._core.call("GET", await self._project.path(f"/assets/{seg(id)}"))

    async def update(
        self,
        id: str,
        *,
        name: str | None = None,
        kind: str | None = None,
        metadata: dict[str, Any] | None = None,
        disabled: bool | None = None,
    ) -> Asset:
        """Change an asset. `disabled=True` cuts its device off at once."""
        return await self._core.call(
            "PATCH",
            await self._project.path(f"/assets/{seg(id)}"),
            body=compact({"name": name, "kind": kind, "metadata": metadata, "disabled": disabled}),
        )

    async def delete(self, id: str) -> None:
        """Delete an asset."""
        await self._core.call("DELETE", await self._project.path(f"/assets/{seg(id)}"))

    async def device_token(self, id: str) -> DeviceToken:
        """Make a device token. The old token stops working."""
        return await self._core.call(
            "POST", await self._project.path(f"/assets/{seg(id)}/device-token")
        )

    async def pairing_code(self, id: str) -> PairingCode:
        """Make a 6-digit pairing code. One active code per asset."""
        return await self._core.call(
            "POST", await self._project.path(f"/assets/{seg(id)}/pairing-code")
        )


class AsyncPositions(AsyncResource):
    """Where your assets are and were. Times are epoch milliseconds."""

    async def last(self, asset: str) -> Position | None:
        """Last position of one asset; None before its first one."""
        return await self._core.call("GET", await self._project.path(f"/assets/{seg(asset)}/last"))

    async def all(self, *, bbox: str | None = None) -> builtins.list[Position]:
        """Last position of every asset, at most 10 000."""
        return await self._core.call("GET", await self._project.path("/last"), query={"bbox": bbox})

    async def history(
        self,
        asset: str,
        *,
        from_: int | None = None,
        to: int | None = None,
        format: HistoryFormat | None = None,
        simplify_z: int | None = None,
    ) -> HistoryGeoJson | HistoryPolyline | str:
        """Track of one asset: at most 31 days and 200 000 points.

        `from_` defaults to 24 hours before `to`, `to` to now. The answer is GeoJSON, or a
        `HistoryPolyline` for `format="polyline"`, or text for `"csv"` and `"gpx"`.
        """
        return await self._core.call(
            "GET",
            await self._project.path(f"/assets/{seg(asset)}/history"),
            query={"from": from_, "to": to, "format": format, "simplify_z": simplify_z},
            read="text" if format in ("csv", "gpx") else "json",
        )


class AsyncTrips(AsyncResource):
    """The drives of your assets."""

    async def list(
        self,
        *,
        asset: str | None = None,
        from_: int | None = None,
        to: int | None = None,
        limit: int | None = None,
        cursor: str | None = None,
    ) -> TripPage:
        """List trips, newest first, one page. `from_` and `to` are epoch milliseconds."""
        return await self._core.call(
            "GET",
            await self._project.path("/trips"),
            query={"asset": asset, "from": from_, "to": to, "limit": limit, "cursor": cursor},
        )

    async def iterate(
        self,
        *,
        asset: str | None = None,
        from_: int | None = None,
        to: int | None = None,
        limit: int | None = None,
        cursor: str | None = None,
    ) -> AsyncIterator[Trip]:
        """Every trip of all pages. `limit` is the page size."""
        while True:
            page = await self.list(asset=asset, from_=from_, to=to, limit=limit, cursor=cursor)
            for trip in page["items"]:
                yield trip
            cursor = page.get("next")
            if not cursor:
                return


class AsyncEvents(AsyncResource):
    """What happened to your assets."""

    async def list(
        self,
        *,
        type: EventType | None = None,
        asset: str | None = None,
        from_: int | None = None,
        to: int | None = None,
        limit: int | None = None,
        cursor: str | None = None,
    ) -> EventPage:
        """List events, newest first, one page. `from_` and `to` are epoch milliseconds."""
        return await self._core.call(
            "GET",
            await self._project.path("/events"),
            query={
                "type": type,
                "asset": asset,
                "from": from_,
                "to": to,
                "limit": limit,
                "cursor": cursor,
            },
        )

    async def iterate(
        self,
        *,
        type: EventType | None = None,
        asset: str | None = None,
        from_: int | None = None,
        to: int | None = None,
        limit: int | None = None,
        cursor: str | None = None,
    ) -> AsyncIterator[Event]:
        """Every event of all pages. `limit` is the page size."""
        while True:
            page = await self.list(
                type=type, asset=asset, from_=from_, to=to, limit=limit, cursor=cursor
            )
            for event in page["items"]:
                yield event
            cursor = page.get("next")
            if not cursor:
                return


class AsyncGeofences(AsyncResource):
    """Areas that raise events."""

    async def list(self) -> builtins.list[Geofence]:
        """List geofences."""
        return await self._core.call("GET", await self._project.path("/geofences"))

    async def create(
        self,
        *,
        name: str,
        geometry: PolygonGeometry,
        rules: GeofenceRules | None = None,
        disabled: bool | None = None,
    ) -> Geofence:
        """Create a geofence."""
        return await self._core.call(
            "POST",
            await self._project.path("/geofences"),
            body=compact(
                {"name": name, "geometry": geometry, "rules": rules, "disabled": disabled}
            ),
        )

    async def get(self, id: str) -> Geofence:
        """Get a geofence."""
        return await self._core.call("GET", await self._project.path(f"/geofences/{seg(id)}"))

    async def update(
        self,
        id: str,
        *,
        name: str | None = None,
        geometry: PolygonGeometry | None = None,
        rules: GeofenceRules | None = None,
        disabled: bool | None = None,
    ) -> Geofence:
        """Change a geofence: send only what changes."""
        return await self._core.call(
            "PATCH",
            await self._project.path(f"/geofences/{seg(id)}"),
            body=compact(
                {"name": name, "geometry": geometry, "rules": rules, "disabled": disabled}
            ),
        )

    async def delete(self, id: str) -> None:
        """Delete a geofence."""
        await self._core.call("DELETE", await self._project.path(f"/geofences/{seg(id)}"))


class AsyncWebhooks(AsyncResource):
    """Where Hyzmat tells your server what happened."""

    async def list(self) -> builtins.list[Webhook]:
        """List webhooks."""
        return await self._core.call("GET", await self._project.path("/webhooks"))

    async def create(
        self, *, url: str, events: Sequence[WebhookEventName] | None = None
    ) -> Webhook:
        """Create a webhook. Without `events` it gets every event."""
        return await self._core.call(
            "POST",
            await self._project.path("/webhooks"),
            body=compact({"url": url, "events": events}),
        )

    async def update(
        self,
        id: int,
        *,
        url: str | None = None,
        events: Sequence[WebhookEventName] | None = None,
        active: bool | None = None,
    ) -> Webhook:
        """Change a webhook: send only what changes."""
        return await self._core.call(
            "PATCH",
            await self._project.path(f"/webhooks/{seg(id)}"),
            body=compact({"url": url, "events": events, "active": active}),
        )

    async def delete(self, id: int) -> None:
        """Delete a webhook."""
        await self._core.call("DELETE", await self._project.path(f"/webhooks/{seg(id)}"))

    async def test(self, id: int) -> None:
        """Send a test `ping` delivery."""
        await self._core.call("POST", await self._project.path(f"/webhooks/{seg(id)}/test"))

    async def deliveries(self, id: int) -> builtins.list[Delivery]:
        """Last 50 deliveries of a webhook."""
        return await self._core.call(
            "GET", await self._project.path(f"/webhooks/{seg(id)}/deliveries")
        )


class AsyncViewerTokens(AsyncResource):
    """Short-lived tokens for browsers that watch the live map."""

    async def create(
        self,
        *,
        assets: Sequence[str] | None = None,
        bbox: Sequence[float] | None = None,
        all: Literal[True] | None = None,
        ttl: int | None = None,
    ) -> ViewerToken:
        """Make a viewer token. Give exactly one of `assets`, `bbox`, `all`. `ttl` is seconds."""
        return await self._core.call(
            "POST",
            "/api/v1/viewer-tokens",
            body=compact({"assets": assets, "bbox": bbox, "all": all, "ttl": ttl}),
        )


class AsyncHyzmatMap:
    """The Hyzmat Maps client. Use it on your server, with an `sk_` key.

    `key` is your API key; without it `HYZMAT_MAP_KEY` is read. `project` is the project id;
    without it `HYZMAT_MAP_PROJECT` is read, else the key is asked once. `timeout` is in
    seconds, `max_retries` is how often a safe request is tried again. Pass `http_client` to set
    proxies or transports; you then close it yourself.
    """

    def __init__(
        self,
        key: str | None = None,
        *,
        project: str | None = None,
        base_url: str = BASE_URL,
        timeout: float = 30.0,
        max_retries: int = 2,
        http_client: httpx.AsyncClient | None = None,
    ) -> None:
        settings = Settings(
            service="map",
            version=__version__,
            env="HYZMAT_MAP_KEY",
            key=key,
            base_url=base_url,
            timeout=timeout,
            max_retries=max_retries,
        )
        self._core = AsyncCore(settings, http_client)
        of = AsyncProject(self._core, project or os.environ.get("HYZMAT_MAP_PROJECT") or None)
        self.places = AsyncPlacesResource(self._core, of)
        self.areas = AsyncAreas(self._core, of)
        self.layers = AsyncLayers(self._core, of)
        self.features = AsyncFeatures(self._core, of)
        self.assets = AsyncAssets(self._core, of)
        self.positions = AsyncPositions(self._core, of)
        self.trips = AsyncTrips(self._core, of)
        self.events = AsyncEvents(self._core, of)
        self.geofences = AsyncGeofences(self._core, of)
        self.webhooks = AsyncWebhooks(self._core, of)
        self.viewer_tokens = AsyncViewerTokens(self._core, of)
        self._of = of

    async def ping(self) -> Ping:
        """What is this key? Its kind and project."""
        return await self._core.call("GET", "/api/v1/ping")

    async def token(self) -> MapToken:
        """A map tile token, valid for at least an hour. Refresh it before `expires`."""
        return await self._core.call("GET", "/api/v1/map/token")

    async def geocode(
        self,
        *,
        q: str,
        limit: int | None = None,
        lang: Lang | None = None,
        near: str | None = None,
        kind: str | None = None,
    ) -> Places:
        """Search places and addresses.

        `near` is `"lat,lon"` (latitude first, unlike routing); `kind` is a comma list of
        `admin`, `place`, `street`, `water`, `poi`, `building`, `address`.
        """
        return await self._core.call(
            "GET",
            "/api/v1/geocode",
            query={"q": q, "limit": limit, "lang": lang, "near": near, "kind": kind},
        )

    async def autocomplete(
        self,
        *,
        q: str,
        near: str | None = None,
        city: str | None = None,
        limit: int | None = None,
        lang: Lang | None = None,
    ) -> Places:
        """Suggest places while the user types. `near` is `"lat,lon"`, latitude first."""
        return await self._core.call(
            "GET",
            "/api/v1/autocomplete",
            query={"q": q, "near": near, "city": city, "limit": limit, "lang": lang},
        )

    async def reverse(
        self, *, lat: float, lon: float, lang: Lang | None = None, radius: int | None = None
    ) -> Reverse:
        """Address of a point. `radius` is the search radius in metres."""
        return await self._core.call(
            "GET",
            "/api/v1/reverse",
            query={"lat": lat, "lon": lon, "lang": lang, "radius": radius},
        )

    async def route(
        self,
        *,
        waypoints: Sequence[LonLat],
        profile: Profile | None = None,
        depart_at: str | int | None = None,
        alternatives: int | None = None,
        steps: bool | None = None,
        lang: Lang | None = None,
        via: Sequence[Waypoint] | None = None,
    ) -> Route:
        """Driving or walking route through `[lon, lat]` points: start, stops, destination."""
        return await self._core.call(
            "POST",
            "/api/v1/route",
            body=compact(
                {
                    "waypoints": waypoints,
                    "profile": profile,
                    "depart_at": depart_at,
                    "alternatives": alternatives,
                    "steps": steps,
                    "lang": lang,
                    "via": via,
                }
            ),
        )

    async def eta(
        self,
        *,
        from_: str,
        to: str,
        profile: Profile | None = None,
        depart_at: str | int | None = None,
    ) -> Eta:
        """Travel time between two points, each `"lon,lat"` (longitude first)."""
        return await self._core.call(
            "GET",
            "/api/v1/eta",
            query={"from": from_, "to": to, "profile": profile, "depart_at": depart_at},
        )

    async def matrix(
        self,
        *,
        sources: Sequence[LonLat],
        targets: Sequence[LonLat],
        profile: Profile | None = None,
        depart_at: str | int | None = None,
    ) -> Matrix:
        """Times and distances between many points: up to 100 sources and 100 targets."""
        return await self._core.call(
            "POST",
            "/api/v1/matrix",
            body=compact(
                {
                    "sources": sources,
                    "targets": targets,
                    "profile": profile,
                    "depart_at": depart_at,
                }
            ),
        )

    async def snap(
        self,
        *,
        points: Sequence[LonLat],
        profile: Profile | None = None,
        radius_m: float | None = None,
        prefer_pickup: bool | None = None,
        lang: Lang | None = None,
    ) -> SnapResult:
        """Move up to 100 points onto the nearest road."""
        return await self._core.call(
            "POST",
            "/api/v1/snap",
            body=compact(
                {
                    "points": points,
                    "profile": profile,
                    "radius_m": radius_m,
                    "prefer_pickup": prefer_pickup,
                    "lang": lang,
                }
            ),
        )

    async def match_trace(
        self,
        *,
        points: Sequence[MatchPoint],
        profile: Profile | None = None,
        lang: Lang | None = None,
    ) -> MatchResult:
        """Match a GPS trail to roads: 2 to 5000 fixes in time order."""
        return await self._core.call(
            "POST",
            "/api/v1/match",
            body=compact({"points": points, "profile": profile, "lang": lang}),
        )

    async def isochrone(
        self,
        *,
        center: LonLat,
        profile: Profile | None = None,
        minutes: Sequence[int] | None = None,
        depart_at: str | int | None = None,
    ) -> Isochrones:
        """Areas reachable within some minutes, as GeoJSON."""
        return await self._core.call(
            "POST",
            "/api/v1/isochrone",
            body=compact(
                {
                    "center": center,
                    "profile": profile,
                    "minutes": minutes,
                    "depart_at": depart_at,
                }
            ),
        )

    async def usage(self, *, from_: str | None = None, to: str | None = None) -> Usage:
        """Daily usage of the project, by default of the last 30 days."""
        return await self._core.call(
            "GET", await self._of.path("/usage"), query={"from": from_, "to": to}
        )

    async def stats(self) -> ProjectStats:
        """Dashboard numbers of the project."""
        return await self._core.call("GET", await self._of.path("/stats"))

    async def close(self) -> None:
        """Closes the connections, unless you passed your own `http_client`."""
        await self._core.close()

    async def __aenter__(self) -> AsyncHyzmatMap:
        return self

    async def __aexit__(
        self,
        exc_type: type[BaseException] | None,
        exc: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        await self.close()

    def __repr__(self) -> str:
        return f"{type(self).__name__}(base_url={self._core.settings.base_url!r})"
