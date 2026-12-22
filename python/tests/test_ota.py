import pytest
from hyzmat_ota import AsyncHyzmatOta, HyzmatError, HyzmatOta
from support import Server, make, reply, result

OTA = (HyzmatOta, AsyncHyzmatOta)
TOKEN = {"name": "ci", "app": "demo", "scopes": ["publish"]}
pytestmark = pytest.mark.anyio


async def test_asks_for_the_app_once(mode: str) -> None:
    server = Server(reply(200, TOKEN), reply(200, []))
    ota = make(mode, OTA, server)
    await result(ota.updates.list())
    await result(ota.updates.list(channel="production"))
    assert [request.url.path for request in server.requests] == [
        "/api/publish/whoami",
        "/api/publish/demo/updates",
        "/api/publish/demo/updates",
    ]


async def test_token_without_app(mode: str) -> None:
    ota = make(mode, OTA, Server(reply(200, {**TOKEN, "app": None})))
    with pytest.raises(HyzmatError) as error:
        await result(ota.builds.list())
    assert error.value.code == "app_required"


async def test_push_names_the_app(mode: str) -> None:
    server = Server(reply(200, {"campaignId": 1}))
    await result(make(mode, OTA, server).push.send(app="other", kind="silent"))
    await result(make(mode, OTA, server, app="demo").push.send(kind="silent"))
    assert [server.sent(0)["app"], server.sent(1)["app"]] == ["other", "demo"]
    assert len(server.requests) == 2
    assert server.requests[0].headers["idempotency-key"]


async def test_latest_build_left_alone_or_cleared(mode: str) -> None:
    server = Server(reply(200, {"affected": 0}))
    versions = make(mode, OTA, server, app="demo").versions
    policy = {"platform": "ios", "distribution": "appstore"}
    await result(versions.set_policy(**policy))
    await result(versions.set_policy(**policy, latestBuildId=None, preview=True))
    assert server.sent(0) == policy
    assert server.sent(1) == {**policy, "latestBuildId": None}
    assert [request.url.query for request in server.requests] == [b"", b"preview=1"]


@pytest.mark.parametrize("status", [200, 201])
async def test_upload(mode: str, status: int) -> None:
    server = Server(reply(status))
    ota = make(mode, OTA, server)
    assert await result(ota.assets.upload("abc", b"\x00\x01", ext=".png")) is None
    request = server.requests[0]
    assert (request.method, request.url.path) == ("PUT", "/api/publish/assets/abc")
    assert request.content == b"\x00\x01"
    assert request.headers["content-type"] == "application/octet-stream"


async def test_publish_is_never_repeated(mode: str) -> None:
    server = Server(reply(503, {}))
    with pytest.raises(HyzmatError):
        ota = make(mode, OTA, server, app="demo")
        await result(ota.updates.publish(channel="production", platforms=[]))
    assert len(server.requests) == 1
