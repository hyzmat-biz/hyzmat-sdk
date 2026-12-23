"""The behaviour all clients share, seen through the SMS client."""

import subprocess
import sys
import traceback
from pathlib import Path

import httpx
import pytest
from hyzmat_sms import AsyncHyzmatSms, HyzmatError, HyzmatSms
from support import Server, fail, http_client, make, reply, result

SMS = (HyzmatSms, AsyncHyzmatSms)
pytestmark = pytest.mark.anyio


async def test_sends_key_agent_query_and_body(mode: str) -> None:
    server = Server(reply(200, {"ok": True}))
    sms = make(mode, SMS, server, base_url="https://test.invalid/api/v1/")
    await result(sms.messages.list(limit=2, from_="+99361000000", status=None))
    await result(sms.messages.send(to="+99361000000", body="Aý"))
    listed, sent = server.requests
    assert str(listed.url) == "https://test.invalid/api/v1/messages?limit=2&from=%2B99361000000"
    assert listed.headers["authorization"] == "Bearer secret-key"
    assert listed.headers["user-agent"] == "hyzmat-sms-python/1.0.0"
    assert sent.headers["content-type"] == "application/json"
    assert server.sent() == {"to": "+99361000000", "body": "Aý"}
    assert sent.extensions["timeout"]["read"] == 30.0


async def test_key_from_environment(mode: str, monkeypatch: pytest.MonkeyPatch) -> None:
    cls = SMS[0] if mode == "sync" else SMS[1]
    with pytest.raises(HyzmatError, match="HYZMAT_SMS_KEY") as error:
        cls()
    assert (error.value.status, error.value.code) == (0, "missing_key")
    for bad in ("two\nlines", "ключ"):
        with pytest.raises(HyzmatError) as error:
            cls(bad)
        assert (error.value.status, error.value.code) == (0, "invalid_key")
        assert bad not in str(error.value)
    monkeypatch.setenv("HYZMAT_SMS_KEY", "from-env\n")
    server = Server()
    await result(cls(http_client=http_client(mode, server)).queue())
    assert server.requests[0].headers["authorization"] == "Bearer from-env"


async def test_error_answer(mode: str) -> None:
    sms = make(mode, SMS, Server(reply(404, {"error": "No such thing", "code": "not_found"})))
    with pytest.raises(HyzmatError) as error:
        await result(sms.messages.get("a/b"))
    assert (error.value.status, error.value.code) == (404, "not_found")
    assert str(error.value) == error.value.message == "No such thing"


async def test_path_is_encoded(mode: str) -> None:
    server = Server()
    await result(make(mode, SMS, server).messages.get("a/b c"))
    assert server.requests[0].url.raw_path == b"/api/v1/messages/a%2Fb%20c"


@pytest.mark.parametrize("bad", ["", ".", ".."])
async def test_refuses_an_id_that_is_no_id(mode: str, bad: str) -> None:
    server = Server()
    with pytest.raises(HyzmatError) as error:
        await result(make(mode, SMS, server).messages.get(bad))
    assert (error.value.status, error.value.code) == (0, "invalid_argument")
    assert not server.requests


async def test_error_page_that_is_not_json(mode: str) -> None:
    sms = make(mode, SMS, Server(reply(413, content=b"<html>")))
    with pytest.raises(HyzmatError) as error:
        await result(sms.queue())
    assert (error.value.status, error.value.code) == (413, "http_413")


async def test_answer_that_is_not_json(mode: str) -> None:
    sms = make(mode, SMS, Server(reply(200, content=b"<html>")))
    with pytest.raises(HyzmatError) as error:
        await result(sms.queue())
    assert (error.value.status, error.value.code) == (200, "invalid_response")


async def test_retries_after_retry_after(mode: str, waits: list[float]) -> None:
    server = Server(
        reply(429, {}, headers={"retry-after": "3"}),
        reply(503, {}, headers={"retry-after": "60"}),
        reply(200, {"queued": 1}),
    )
    assert await result(make(mode, SMS, server).queue()) == {"queued": 1}
    assert len(server.requests) == 3
    assert waits == [3.0, 60.0]


async def test_a_long_retry_after_fails_at_once(mode: str, waits: list[float]) -> None:
    body = {"error": "The quota is used up", "code": "quota_exceeded"}
    server = Server(reply(429, body, headers={"retry-after": "3600"}))
    with pytest.raises(HyzmatError) as error:
        await result(make(mode, SMS, server).queue())
    assert error.value.code == "quota_exceeded"
    assert (len(server.requests), waits) == (1, [])


async def test_stops_after_max_retries(mode: str, waits: list[float]) -> None:
    server = Server(reply(503, {"error": "Busy", "code": "busy"}))
    with pytest.raises(HyzmatError) as error:
        await result(make(mode, SMS, server, max_retries=1).queue())
    assert error.value.code == "busy"
    assert len(server.requests) == 2
    assert 0.375 <= waits[0] <= 0.625


async def test_never_repeats_an_unsafe_post(mode: str) -> None:
    server = Server(reply(503, {}), reply(200, {}))
    with pytest.raises(HyzmatError):
        await result(make(mode, SMS, server).messages.cancel("msg_1"))
    assert len(server.requests) == 1


async def test_repeats_a_send_with_the_same_key(mode: str) -> None:
    server = Server(reply(503, {}), reply(202, {"id": "msg_1"}))
    await result(make(mode, SMS, server).messages.send(to="+99361000000", body="x"))
    first, second = (request.headers["idempotency-key"] for request in server.requests)
    assert first == second


async def test_gives_up_in_time(mode: str) -> None:
    server = Server(fail(httpx.ReadTimeout))
    with pytest.raises(HyzmatError) as error:
        await result(make(mode, SMS, server, max_retries=0, timeout=1.5).queue())
    assert (error.value.status, error.value.code) == (0, "timeout")
    assert server.requests[0].extensions["timeout"]["read"] == 1.5


async def test_network_error_is_retried(mode: str) -> None:
    server = Server(fail(httpx.ConnectError))
    with pytest.raises(HyzmatError) as error:
        await result(make(mode, SMS, server).queue())
    assert (error.value.status, error.value.code) == (0, "network")
    assert len(server.requests) == 3


async def test_never_shows_the_key(mode: str) -> None:
    sms = make(mode, SMS, Server(fail(httpx.ConnectError)), max_retries=0)
    with pytest.raises(HyzmatError) as error:
        await result(sms.queue())
    shown = repr(sms) + str(sms) + repr(error.value) + repr(sms._core.settings)
    shown += "".join(traceback.format_exception(error.value))
    assert "secret-key" not in shown


async def test_closes_only_its_own_http_client() -> None:
    with HyzmatSms("k") as own:
        pass
    assert own._core._http.is_closed
    async with AsyncHyzmatSms("k") as own_async:
        pass
    assert own_async._core._http.is_closed

    mine = httpx.Client()
    with HyzmatSms("k", http_client=mine):
        pass
    assert not mine.is_closed
    mine.close()


def test_sync_clients_are_up_to_date() -> None:
    script = Path(__file__).resolve().parent.parent / "scripts" / "unasync.py"
    done = subprocess.run([sys.executable, str(script), "--check"], capture_output=True, text=True)
    assert done.returncode == 0, done.stdout + done.stderr
