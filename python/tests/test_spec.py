"""Every method against the OpenAPI files: paths, parameters, bodies, examples and types."""

import json
import re
import types
from collections.abc import Sequence
from typing import Any, Union, get_args, get_origin

import pytest
from hyzmat_map import AsyncHyzmatMap, HyzmatMap
from hyzmat_ota import AsyncHyzmatOta, HyzmatOta
from hyzmat_pos import AsyncHyzmatPos, HyzmatPos
from hyzmat_sms import AsyncHyzmatSms, HyzmatSms
from hyzmat_track import AsyncHyzmatTrack, HyzmatTrack
from support import MODES, Server, load_spec, make, reply, result
from typing_extensions import get_type_hints, is_typeddict

LON_LAT = [58.38, 37.95]
AREA = {"type": "Polygon", "coordinates": []}
POINT = {"type": "Point", "coordinates": LON_LAT}
VARIANTS = [{"option_1": "M", "price_minor": 1}]
FEATURE = {"type": "Feature", "geometry": POINT}

# (operationId, method, positional arguments, keyword arguments)
CALLS: dict[str, list[tuple[str, str, tuple[Any, ...], dict[str, Any]]]] = {
    "sms": [
        ("sendMessage", "messages.send", (), {"to": "+99361000000", "body": "x"}),
        ("listMessages", "messages.list", (), {"limit": 1, "direction": "in", "from_": "x"}),
        ("getMessage", "messages.get", ("msg_1",), {}),
        ("cancelMessage", "messages.cancel", ("msg_1",), {}),
        ("retryMessage", "messages.retry", ("msg_1",), {}),
        ("listDevices", "devices.list", (), {"limit": 1}),
        ("getDevice", "devices.get", (1,), {}),
        ("listWebhooks", "webhooks.list", (), {}),
        ("createWebhook", "webhooks.create", (), {"url": "https://example.com"}),
        ("updateWebhook", "webhooks.update", (1,), {"active": False}),
        ("deleteWebhook", "webhooks.delete", (1,), {}),
        ("testWebhook", "webhooks.test", (1,), {}),
        ("listWebhookDeliveries", "webhooks.deliveries", (1,), {"limit": 1}),
        ("getQueue", "queue", (), {}),
        ("getStats", "stats", (), {"days": 7}),
    ],
    "map": [
        ("ping", "ping", (), {}),
        ("getMapToken", "token", (), {}),
        ("geocode", "geocode", (), {"q": "x", "near": "37.9,58.4", "kind": "poi"}),
        ("autocomplete", "autocomplete", (), {"q": "x", "city": "Aşgabat"}),
        ("reverseGeocode", "reverse", (), {"lat": 37.9, "lon": 58.4}),
        ("listPopularPlaces", "places.popular", (), {"city": "Mary"}),
        ("selectGeocodeResult", "places.select", (), {"id": "n1"}),
        ("listAdminAreas", "areas.list", (), {"level": 4}),
        ("getAdminGeometry", "areas.geometry", (1,), {"simplify": 0.001}),
        ("computeRoute", "route", (), {"waypoints": [LON_LAT, LON_LAT], "steps": True}),
        ("getEta", "eta", (), {"from_": "58.4,37.9", "to": "58.5,37.9"}),
        ("computeMatrix", "matrix", (), {"sources": [LON_LAT], "targets": [LON_LAT]}),
        ("snapPoints", "snap", (), {"points": [LON_LAT]}),
        ("matchTrace", "match_trace", (), {"points": []}),
        ("computeIsochrone", "isochrone", (), {"center": LON_LAT, "minutes": [5]}),
        ("listLayers", "layers.list", (), {}),
        ("createLayer", "layers.create", (), {"name": "x", "kind": "point"}),
        ("getLayer", "layers.get", ("lyr_1",), {}),
        ("updateLayer", "layers.update", ("lyr_1",), {"public": True}),
        ("deleteLayer", "layers.delete", ("lyr_1",), {}),
        ("listFeatures", "features.list", ("lyr_1",), {"near": "58.4,37.9", "radius": 5}),
        ("createFeatures", "features.create", ("lyr_1", FEATURE), {}),
        ("queryFeatures", "features.query", ("lyr_1",), {"q": "x"}),
        ("getFeature", "features.get", ("lyr_1", "ftr_1"), {}),
        ("replaceFeature", "features.replace", ("lyr_1", "ftr_1"), {"geometry": POINT}),
        ("updateFeature", "features.update", ("lyr_1", "ftr_1"), {"properties": {"a": None}}),
        ("deleteFeature", "features.delete", ("lyr_1", "ftr_1"), {}),
        ("importFeatures", "features.import_data", ("lyr_1", "lat,lon\n"), {"format": "csv"}),
        ("exportFeatures", "features.export", ("lyr_1",), {}),
        ("listAssets", "assets.list", (), {"limit": 1}),
        ("createAsset", "assets.create", (), {"name": "x"}),
        ("getAsset", "assets.get", ("ast_1",), {}),
        ("updateAsset", "assets.update", ("ast_1",), {"disabled": True}),
        ("deleteAsset", "assets.delete", ("ast_1",), {}),
        ("createDeviceToken", "assets.device_token", ("ast_1",), {}),
        ("createPairingCode", "assets.pairing_code", ("ast_1",), {}),
        ("getLastPosition", "positions.last", ("ast_1",), {}),
        ("listLastPositions", "positions.all", (), {"bbox": "1,2,3,4"}),
        ("getPositionHistory", "positions.history", ("ast_1",), {"from_": 1, "to": 2}),
        ("listTrips", "trips.list", (), {"asset": "ast_1", "from_": 1}),
        ("listEvents", "events.list", (), {"type": "trip.ended", "to": 2}),
        ("listGeofences", "geofences.list", (), {}),
        ("createGeofence", "geofences.create", (), {"name": "x", "geometry": AREA}),
        ("getGeofence", "geofences.get", ("gfn_1",), {}),
        ("updateGeofence", "geofences.update", ("gfn_1",), {"disabled": True}),
        ("deleteGeofence", "geofences.delete", ("gfn_1",), {}),
        ("listWebhooks", "webhooks.list", (), {}),
        ("createWebhook", "webhooks.create", (), {"url": "https://example.com"}),
        ("updateWebhook", "webhooks.update", (1,), {"events": ["*"]}),
        ("deleteWebhook", "webhooks.delete", (1,), {}),
        ("testWebhook", "webhooks.test", (1,), {}),
        ("listWebhookDeliveries", "webhooks.deliveries", (1,), {}),
        ("getUsage", "usage", (), {"from_": "2026-12-01"}),
        ("getProjectStats", "stats", (), {}),
        ("createViewerToken", "viewer_tokens.create", (), {"all": True}),
    ],
    "ota": [
        ("getTokenInfo", "whoami", (), {}),
        ("listUpdates", "updates.list", (), {"limit": 1}),
        ("publishUpdate", "updates.publish", (), {"channel": "x", "platforms": []}),
        ("promoteUpdate", "updates.promote", (), {"groupId": "g", "toChannel": "x"}),
        ("rollbackUpdate", "updates.rollback", (), {"channel": "x", "embedded": True}),
        ("setRollout", "updates.rollout", (), {"groupId": "g", "pct": 50}),
        ("haltUpdate", "updates.halt", (), {"groupId": "g"}),
        ("checkAssets", "assets.check", (["h"],), {}),
        ("uploadAsset", "assets.upload", ("h", b"x"), {"ext": ".js", "type": "text/plain"}),
        ("listBuilds", "builds.list", (), {}),
        (
            "addBuild",
            "builds.add",
            (),
            {"platform": "ios", "distribution": "appstore", "version": "1", "buildNumber": 1},
        ),
        (
            "setVersionPolicy",
            "versions.set_policy",
            (),
            {"platform": "ios", "distribution": "appstore", "preview": True},
        ),
        ("getVersion", "versions.get", (), {"platform": "ios", "build": 1}),
        (
            "setSigningKey",
            "signing.set",
            (),
            {"privateKeyPem": "a", "publicKeyPem": "b", "certificatePem": "c"},
        ),
        ("sendPush", "push.send", (), {"kind": "silent"}),
    ],
    "track": [
        ("createEvents", "events.send", ({"name": "x"},), {}),
        ("createRelease", "releases.create", (), {"platform": "ios", "version": "1"}),
        (
            "getStatsOverview",
            "stats.overview",
            (),
            {"range": "custom", "from_": "x", "to": "y", "country": "TM", "event": "e"},
        ),
        ("getStatsActive", "stats.active", (), {"platform": "ios"}),
        (
            "getStatsBreakdown",
            "stats.breakdown",
            (),
            {"dim": "page", "count": "visits", "page": "/"},
        ),
        ("getStatsProps", "stats.props", (), {"event": "e", "prop": "total", "os": "x"}),
        ("getStatsRetention", "stats.retention", (), {}),
        ("getStatsVersions", "stats.versions", (), {}),
        ("listStatsReleases", "stats.releases", (), {}),
        ("getStatsInstalls", "stats.installs", (), {}),
        ("getStatsHours", "stats.hours", (), {"event": "e"}),
        ("getStatsOnline", "stats.online", (), {}),
        ("listMonitors", "monitors.list", (), {"limit": 1}),
        ("createMonitor", "monitors.create", (), {"name": "x", "url": "https://example.com"}),
        ("getMonitor", "monitors.get", ("m1",), {}),
        ("updateMonitor", "monitors.update", ("m1",), {"paused": True}),
        ("deleteMonitor", "monitors.delete", ("m1",), {}),
        ("listMonitorChecks", "monitors.checks", ("m1",), {"range": "24h"}),
        ("listMonitorIncidents", "monitors.incidents", ("m1",), {"limit": 1}),
    ],
    "pos": [
        ("getKey", "me", (), {}),
        ("listShops", "shops.list", (), {}),
        ("getShop", "shops.get", ("s",), {}),
        ("updateShop", "shops.update", ("s",), {"online_buffer_milli": 1000}),
        ("listProducts", "products.list", (), {"barcode": "1", "ids": ["a", "b"]}),
        ("getProductPhoto", "products.photo", ("p",), {}),
        ("setProductPhoto", "products.set_photo", ("p", b"x"), {"content_type": "image/png"}),
        ("createProduct", "products.create", (), {"shop_id": "s", "name": "x", "price_minor": 1}),
        ("updateProduct", "products.update", ("p",), {"brand": None, "expected": {}}),
        ("listProductGroups", "product_groups.list", (), {"limit": 1}),
        ("getProductGroupPhoto", "product_groups.photo", ("g",), {}),
        (
            "createProductGroup",
            "product_groups.create",
            (),
            {"shop_id": "s", "name": "x", "option_1_name": "S", "variants": VARIANTS},
        ),
        ("updateProductGroup", "product_groups.update", ("g",), {"name": "x"}),
        ("addProductGroupVariants", "product_groups.add_variants", ("g",), {"variants": VARIANTS}),
        ("listCategories", "categories.list", (), {}),
        ("createCategory", "categories.create", (), {"shop_id": "s", "name": "x"}),
        ("updateCategory", "categories.update", ("c",), {"sort_order": 2}),
        ("listCustomers", "customers.list", (), {"phone": "+99361000000"}),
        ("createCustomer", "customers.create", (), {"shop_id": "s", "name": "x"}),
        ("updateCustomer", "customers.update", ("c",), {"phone": None}),
        ("listStock", "stock.list", (), {}),
        ("getStock", "stock.get", ("p",), {}),
        (
            "createStockMove",
            "stock.move",
            (),
            {"shop_id": "s", "product_id": "p", "qty_milli": 1, "reason": "found"},
        ),
        ("listSales", "sales.list", (), {"from_": "2026-12-01T00:00:00Z", "newest": True}),
        ("getSale", "sales.get", ("s",), {}),
        ("listRefunds", "refunds.list", (), {"sale_id": "s"}),
        ("getRefund", "refunds.get", ("r",), {}),
        ("listOrders", "orders.list", (), {"state": "new"}),
        ("getOrder", "orders.get", ("o",), {}),
        (
            "createOrder",
            "orders.create",
            (),
            {"shop_id": "s", "external_ref": "7", "lines": [{"product_id": "p", "qty_milli": 1}]},
        ),
        ("cancelOrder", "orders.cancel", ("o",), {"reason": "x"}),
        ("listChanges", "changes.list", (), {"cursor": "c"}),
        ("listCommands", "commands.list", (), {"waiting": True}),
        ("getCommand", "commands.get", ("c",), {"wait": 5}),
        ("listLinks", "links.list", (), {"resource": "product"}),
        (
            "putLink",
            "links.put",
            (),
            {"resource": "product", "external_id": "7", "shop_id": "s", "id": "p"},
        ),
        ("deleteLink", "links.delete", ("product", "7"), {"shop_id": "s"}),
        ("listWebhooks", "webhooks.list", (), {}),
        ("createWebhook", "webhooks.create", (), {"url": "https://example.com"}),
        ("getWebhook", "webhooks.get", ("w",), {}),
        ("updateWebhook", "webhooks.update", ("w",), {"active": False}),
        ("deleteWebhook", "webhooks.delete", ("w",), {}),
        ("testWebhook", "webhooks.test", ("w",), {}),
        ("listWebhookDeliveries", "webhooks.deliveries", ("w",), {"limit": 1}),
        ("getSandboxTill", "sandbox.till", (), {}),
        ("setSandboxTill", "sandbox.set_till", (), {"is_online": True, "orders": "accept"}),
        (
            "createSandboxSale",
            "sandbox.sale",
            (),
            {"shop_id": "s", "lines": [{"product_id": "p", "qty_milli": 1}]},
        ),
        ("resetSandbox", "sandbox.reset", (), {}),
        ("getProduct", "products.get", ("x",), {}),
        ("deleteProduct", "products.delete", ("x",), {}),
        ("getProductGroup", "product_groups.get", ("x",), {}),
        ("deleteProductGroup", "product_groups.delete", ("x",), {}),
        ("getCategory", "categories.get", ("x",), {}),
        ("deleteCategory", "categories.delete", ("x",), {}),
        ("getCustomer", "customers.get", ("x",), {}),
        ("deleteCustomer", "customers.delete", ("x",), {}),
    ],
}

# Calls of phones, trackers, browsers and our own checks have no method.
LEFT_OUT = {
    "sms": {"pairDevice"},
    "map": {
        "getHealth",
        "getReady",
        "pairDevice",
        "uploadPositions",
        "connectDevice",
        "connectLive",
    },
    "ota": {
        "getManifest",
        "getAsset",
        "downloadBuild",
        "verifyTesterInvite",
        "sendDeviceEvents",
        "registerPushToken",
        "openDeviceSocket",
    },
    "track": {"ingestEvents"},
    "pos": set(),
}

CLIENTS = {
    "sms": ((HyzmatSms, AsyncHyzmatSms), {}),
    "map": ((HyzmatMap, AsyncHyzmatMap), {"project": "prj_1"}),
    "ota": ((HyzmatOta, AsyncHyzmatOta), {"app": "demo"}),
    "track": ((HyzmatTrack, AsyncHyzmatTrack), {}),
    "pos": ((HyzmatPos, AsyncHyzmatPos), {}),
}

BASES = {"sms": "/api/v1", "map": "", "ota": "/api", "track": "", "pos": "/api/v1"}
# These give back the list itself, without its `data` wrapper.
UNWRAPPED = {("track", "monitors.list"), ("track", "monitors.incidents"), ("pos", "shops.list")}

SPECS = {service: load_spec(service) for service in CALLS}


def operations(service: str) -> dict[str, tuple[str, str, dict[str, Any], list[Any]]]:
    found = {}
    for path, item in SPECS[service]["paths"].items():
        for method, operation in item.items():
            if isinstance(operation, dict) and "operationId" in operation:
                parameters = item.get("parameters", []) + operation.get("parameters", [])
                found[operation["operationId"]] = (method.upper(), path, operation, parameters)
    return found


def deref(service: str, node: Any) -> Any:
    while isinstance(node, dict) and "$ref" in node:
        target: Any = SPECS[service]
        for part in node["$ref"].removeprefix("#/").split("/"):
            target = target[part]
        node = target
    return node


def success(service: str, operation: dict[str, Any]) -> tuple[int, dict[str, Any] | None]:
    """The first successful status of an operation, and its JSON content if it has one."""
    for status, response in operation["responses"].items():
        if status.startswith("2"):
            content = deref(service, response).get("content", {})
            media = next((value for name, value in content.items() if "json" in name), None)
            return int(status), media
    raise AssertionError("no successful answer")


def check_type(service: str, schema: Any, hint: Any, where: str) -> None:
    """`hint` must have every required field of `schema`, and allow null where it does."""
    schema = deref(service, schema)
    if hint is Any or not isinstance(schema, dict):
        return
    options = get_args(hint) if get_origin(hint) in (Union, types.UnionType) else (hint,)
    for branch in schema.get("oneOf") or schema.get("anyOf") or [schema]:
        branch = deref(service, branch)
        kinds = branch.get("type")
        kinds = kinds if isinstance(kinds, list) else [kinds]
        if "null" in kinds:
            assert type(None) in options, f"{where} may be null"
        if "properties" in branch:
            required = set(branch.get("required", []))
            matches = [o for o in options if is_typeddict(o) and required <= o.__required_keys__]
            assert matches, f"{where}: no type has the required {sorted(required)}"
            best = max(
                matches, key=lambda o: len(set(branch["properties"]) & set(o.__annotations__))
            )
            hints = get_type_hints(best)
            for name, child in branch["properties"].items():
                if name in hints:
                    check_type(service, child, hints[name], f"{where}.{name}")
                else:
                    assert name not in required, f"{where}.{name} is missing"
        elif "array" in kinds and isinstance(branch.get("items"), dict):
            lists = [o for o in options if get_origin(o) in (list, Sequence)]
            assert lists, f"{where} is a list"
            check_type(service, branch["items"], get_args(lists[0])[0], f"{where}[]")


def method_of(client: Any, dotted: str) -> Any:
    for part in dotted.split("."):
        client = getattr(client, part)
    return client


@pytest.mark.parametrize("service", CALLS)
def test_every_operation_has_a_method(service: str) -> None:
    covered = {operation for operation, *_ in CALLS[service]}
    assert covered == set(operations(service)) - LEFT_OUT[service]


@pytest.mark.anyio
@pytest.mark.parametrize("mode", MODES)
@pytest.mark.parametrize(
    ("service", "call"),
    [pytest.param(s, c, id=f"{s}.{c[1]}") for s, calls in CALLS.items() for c in calls],
)
async def test_method_matches_the_spec(mode: str, service: str, call: Any) -> None:
    operation_id, dotted, args, kwargs = call
    method, path, operation, parameters = operations(service)[operation_id]
    status, media = success(service, operation)
    example = media.get("example") if media else None
    server = Server(reply(status) if media is None else reply(status, content=_encode(example)))
    classes, options = CLIENTS[service]
    function = method_of(make(mode, classes, server, **options), dotted)

    unwrapped = (service, dotted) in UNWRAPPED
    expected = example["data"] if unwrapped else example
    if dotted.endswith(".photo"):
        expected = b""
    assert await result(function(*args, **kwargs)) == expected

    (request,) = server.requests
    assert request.method == method
    pattern = BASES[service] + re.sub(r"\{[^}]+\}", "[^/]+", path)
    assert re.fullmatch(pattern, request.url.path), f"{request.url.path} is not {path}"

    query = {p["name"]: p for p in parameters if p.get("in") == "query"}
    assert set(request.url.params) <= set(query)
    assert {name for name, p in query.items() if p.get("required")} <= set(request.url.params)

    bodies = operation.get("requestBody", {}).get("content", {})
    if "application/json" in bodies:
        schema = deref(service, bodies["application/json"]["schema"])
        if "properties" in schema:
            sent = server.sent()
            assert set(sent) <= set(schema["properties"])
            assert set(schema.get("required", [])) <= set(sent)

    if media is not None:
        answer = get_type_hints(function)["return"]
        schema = media["schema"]
        if unwrapped:
            schema = deref(service, schema)["properties"]["data"]
        check_type(service, schema, answer, operation_id)


def _encode(example: Any) -> bytes:
    return json.dumps(example).encode()
