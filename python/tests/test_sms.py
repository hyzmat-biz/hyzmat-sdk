import json

import hyzmat_map
import hyzmat_sms
import hyzmat_track
import pytest
from hyzmat_sms import AsyncHyzmatSms, HyzmatError, HyzmatSms
from support import SPEC, Server, collect, make, reply, result

SMS = (HyzmatSms, AsyncHyzmatSms)
VECTORS = json.loads((SPEC / "webhook-vectors.json").read_text("utf-8"))


def page(*ids: str, **cursors: str | None) -> dict[str, object]:
    return {"messages": [{"id": id} for id in ids], "next_before": None, **cursors}


@pytest.mark.anyio
async def test_send_creates_a_key_or_takes_yours(mode: str) -> None:
    server = Server(reply(202, {"id": "msg_1"}))
    sms = make(mode, SMS, server)
    for _ in range(2):
        await result(sms.messages.send(to="+99361000000", body="x"))
    await result(sms.messages.send(to="+99361000000", body="x", idempotency_key="order-7"))
    keys = [request.headers["idempotency-key"] for request in server.requests]
    assert len(set(keys)) == 3 and keys[2] == "order-7"


@pytest.mark.anyio
async def test_iterate_newest_first(mode: str) -> None:
    server = Server(reply(200, page("3", "2", next_before="c1")), reply(200, page("1")))
    items = await collect(make(mode, SMS, server).messages.iterate(limit=2))
    assert [item["id"] for item in items] == ["3", "2", "1"]
    assert [request.url.params.get("before") for request in server.requests] == [None, "c1"]


@pytest.mark.anyio
async def test_iterate_forward(mode: str) -> None:
    server = Server(
        reply(200, page("1", "2", next_after="2")),
        reply(200, page(next_after="2")),
    )
    items = await collect(make(mode, SMS, server).messages.iterate(after=""))
    assert [item["id"] for item in items] == ["1", "2"]
    assert [request.url.params.get("after") for request in server.requests] == ["", "2"]


@pytest.mark.parametrize("vector", VECTORS["vectors"], ids=lambda vector: vector["name"])
@pytest.mark.parametrize(
    "verify",
    [hyzmat_sms.verify_webhook, hyzmat_map.verify_webhook, hyzmat_track.verify_webhook],
)
def test_webhook_vectors(vector, verify, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr("hyzmat_core._webhook.time.time", lambda: float(vector["now"]))
    names = VECTORS["header_names"]
    headers = {
        names["timestamp"].lower(): vector["timestamp"],
        names["signature"].upper(): vector["signature"],
    }
    for body in (vector["body"], vector["body"].encode()):
        if vector["valid"]:
            assert verify(body, headers, vector["secret"]) == json.loads(vector["body"])
        else:
            with pytest.raises(HyzmatError) as error:
                verify(body, headers, vector["secret"])
            assert (error.value.status, error.value.code) == (0, "invalid_signature")


def test_webhook_with_an_empty_secret() -> None:
    with pytest.raises(HyzmatError, match="secret is empty"):
        hyzmat_sms.verify_webhook(b"{}", {}, "")


def test_webhook_without_headers() -> None:
    with pytest.raises(HyzmatError, match="missing"):
        hyzmat_sms.verify_webhook(b"{}", {}, "whsec_test")
