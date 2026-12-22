import pytest
from hyzmat_map import AsyncHyzmatMap, HyzmatError, HyzmatMap
from support import Server, collect, make, reply, result

MAP = (HyzmatMap, AsyncHyzmatMap)
pytestmark = pytest.mark.anyio


async def test_asks_for_the_project_once(mode: str) -> None:
    server = Server(reply(200, {"kind": "sk", "project": "prj_1"}), reply(200, []))
    maps = make(mode, MAP, server)
    await result(maps.layers.list())
    await result(maps.geofences.list())
    assert [request.url.path for request in server.requests] == [
        "/api/v1/ping",
        "/api/v1/projects/prj_1/layers",
        "/api/v1/projects/prj_1/geofences",
    ]


async def test_project_from_option_and_environment(
    mode: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    server = Server(reply(200, []))
    await result(make(mode, MAP, server, project="prj_2").layers.list())
    monkeypatch.setenv("HYZMAT_MAP_PROJECT", "prj_3")
    await result(make(mode, MAP, server).layers.list())
    assert [request.url.path for request in server.requests] == [
        "/api/v1/projects/prj_2/layers",
        "/api/v1/projects/prj_3/layers",
    ]


async def test_key_without_project(mode: str) -> None:
    maps = make(mode, MAP, Server(reply(200, {"kind": "session", "project": None})))
    with pytest.raises(HyzmatError) as error:
        await result(maps.stats())
    assert error.value.code == "project_required"


@pytest.mark.parametrize(
    ("data", "format", "content_type"),
    [
        ({"type": "FeatureCollection", "features": []}, None, "application/geo+json"),
        (b'\xef\xbb\xbf {"type":"FeatureCollection"}', None, "application/geo+json"),
        ("lat,lon\n37.9,58.4\n", None, "text/csv"),
        ("lat,lon\n37.9,58.4\n", "csv", "text/csv"),
    ],
)
async def test_import(mode: str, data, format, content_type: str) -> None:
    server = Server(reply(200, {"imported": 1}))
    maps = make(mode, MAP, server, project="prj_1")
    await result(maps.features.import_data("lyr_1", data, format=format))
    assert server.requests[0].headers["content-type"] == content_type


async def test_history_as_text(mode: str) -> None:
    server = Server(reply(200, content=b"ts,lat,lon\n"))
    maps = make(mode, MAP, server, project="prj_1")
    text = await result(maps.positions.history("ast_1", from_=1, to=2, format="csv"))
    assert text == "ts,lat,lon\n"
    assert dict(server.requests[0].url.params) == {"from": "1", "to": "2", "format": "csv"}


async def test_no_position_yet(mode: str) -> None:
    maps = make(mode, MAP, Server(reply(200, content=b"null")), project="prj_1")
    assert await result(maps.positions.last("ast_1")) is None


async def test_iterate_features(mode: str) -> None:
    server = Server(
        reply(200, {"features": [{"id": "a"}], "next": "a"}),
        reply(200, {"features": [{"id": "b"}], "next": None}),
    )
    maps = make(mode, MAP, server, project="prj_1")
    items = await collect(maps.features.iterate("lyr_1", bbox="1,2,3,4"))
    assert [item["id"] for item in items] == ["a", "b"]
    assert [request.url.params.get("after") for request in server.requests] == [None, "a"]


async def test_iterate_assets(mode: str) -> None:
    server = Server(reply(200, [{"id": "a"}, {"id": "b"}]), reply(200, []))
    items = await collect(make(mode, MAP, server, project="prj_1").assets.iterate(limit=2))
    assert [item["id"] for item in items] == ["a", "b"]
    assert server.requests[1].url.params.get("after") == "b"


@pytest.mark.parametrize("resource", ["trips", "events"])
async def test_iterate_with_cursor(mode: str, resource: str) -> None:
    server = Server(
        reply(200, {"items": [{"id": "a"}], "next": "a"}),
        reply(200, {"items": [{"id": "b"}], "next": None}),
    )
    maps = make(mode, MAP, server, project="prj_1")
    items = await collect(getattr(maps, resource).iterate())
    assert [item["id"] for item in items] == ["a", "b"]
    assert server.requests[1].url.params.get("cursor") == "a"
