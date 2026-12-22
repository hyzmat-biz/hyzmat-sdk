import hmac
import json
import time

import pytest
from hyzmat_track import AsyncHyzmatTrack, HyzmatTrack, verify_webhook
from support import Server, make, reply, result

TRACK = (HyzmatTrack, AsyncHyzmatTrack)


@pytest.mark.anyio
async def test_send_wraps_one_event_or_a_list(mode: str) -> None:
    server = Server(reply(202, {"accepted": 1}))
    track = make(mode, TRACK, server)
    await result(track.events.send({"name": "a"}))
    await result(track.events.send([{"name": "a"}, {"name": "b"}]))
    assert server.sent(0) == {"events": [{"name": "a"}]}
    assert server.sent(1) == {"events": [{"name": "a"}, {"name": "b"}]}


@pytest.mark.anyio
async def test_stats_sends_the_range_and_filters(mode: str) -> None:
    server = Server(reply(200, {}))
    stats = make(mode, TRACK, server).stats
    await result(stats.overview(range="custom", from_="2026-12-01", country="TM"))
    (request,) = server.requests
    assert request.url.path == "/api/v1/stats/overview"
    assert dict(request.url.params) == {"range": "custom", "from": "2026-12-01", "country": "TM"}


@pytest.mark.anyio
async def test_update_clears_only_what_is_none(mode: str) -> None:
    server = Server(reply(200, {}))
    monitors = make(mode, TRACK, server).monitors
    await result(monitors.update("m1", paused=False))
    await result(monitors.update("m1", keyword=None, alert_webhook_url=None))
    assert server.sent(0) == {"paused": False}
    assert server.sent(1) == {"keyword": None, "alert_webhook_url": None}


def test_webhook_gives_back_the_event() -> None:
    body = json.dumps({"event": "monitor.down", "created_at": 1, "data": {}})
    timestamp = str(int(time.time()))
    digest = hmac.new(b"secret", f"{timestamp}.{body}".encode(), "sha256").hexdigest()
    headers = {"X-Hyzmat-Timestamp": timestamp, "X-Hyzmat-Signature": f"sha256={digest}"}
    assert verify_webhook(body, headers, "secret")["event"] == "monitor.down"
