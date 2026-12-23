import json
import os
import pickle
import struct
import zlib
from math import inf
from pathlib import Path
from uuid import uuid4

import httpx
import pytest
from hyzmat_core import _async_core, _sync_core
from hyzmat_pos import AsyncHyzmatPos, HyzmatError, HyzmatPos, _async, _sync, verify_webhook
from support import SPEC, Server, collect, load_spec, make, reply, result

POS = (HyzmatPos, AsyncHyzmatPos)
VECTORS = json.loads((SPEC / "webhook-vectors.json").read_text("utf-8"))
# A folder with `pos.json`: the real server of Hyzmat POS on this computer, started there by
# TestServeTheSandbox.
FOLDER = os.environ.get("HYZMAT_POS_SERVE")


def command(status: str) -> object:
    return reply(200, {"id": "c1", "status": status})


@pytest.fixture
def clock(monkeypatch: pytest.MonkeyPatch) -> list[float]:
    """Time that only moves when somebody waits."""
    now = [0.0]

    def pause(seconds: float) -> None:
        now[0] += seconds

    async def async_pause(seconds: float) -> None:
        now[0] += seconds

    for module in (_sync, _sync_core):
        monkeypatch.setattr(module, "sleep", pause)
    for module in (_async, _async_core):
        monkeypatch.setattr(module, "sleep", async_pause)
    for module in (_sync, _async):
        monkeypatch.setattr(module, "monotonic", lambda: now[0])
    return now


@pytest.mark.anyio
async def test_every_write_has_its_own_key_or_yours(mode: str, clock: list[float]) -> None:
    server = Server(reply(503, {}), command("waiting"))
    pos = make(mode, POS, server)
    await result(pos.products.delete("p"))
    await result(pos.products.update("p", price_minor=1, brand=None))
    photo = pos.products.set_photo("p", b"\x89PNG", content_type="image/png", idempotency_key="k7")
    await result(photo)
    keys = [request.headers["idempotency-key"] for request in server.requests]
    assert keys[0] == keys[1] != keys[2] and keys[3] == "k7"
    assert server.sent(2) == {"price_minor": 1, "brand": None}
    assert server.requests[3].content == b"\x89PNG"
    assert server.requests[3].headers["content-type"] == "image/png"


@pytest.mark.anyio
async def test_an_empty_key_is_none_and_a_wrong_one_is_not_sent(mode: str) -> None:
    server = Server(command("waiting"))
    pos = make(mode, POS, server)
    await result(pos.products.delete("p", idempotency_key=" "))
    assert len(server.requests[0].headers["idempotency-key"]) == 36
    for key in ("sargyt-№7", "k" * 129):
        with pytest.raises(HyzmatError) as failed:
            await result(pos.products.delete("p", idempotency_key=key))
        assert failed.value.code == "invalid_argument"
    assert len(server.requests) == 1


@pytest.mark.anyio
async def test_iterate_walks_all_pages(mode: str) -> None:
    server = Server(
        reply(200, {"data": [{"id": "1"}, {"id": "2"}], "next_cursor": "n"}),
        reply(200, {"data": [{"id": "3"}], "next_cursor": None}),
    )
    items = await collect(make(mode, POS, server).sales.iterate(from_="x", newest=True))
    assert [item["id"] for item in items] == ["1", "2", "3"]
    queries = [dict(request.url.params) for request in server.requests]
    assert queries == [
        {"from": "x", "newest": "true"},
        {"from": "x", "newest": "true", "cursor": "n"},
    ]


@pytest.mark.anyio
async def test_wait_for_the_till(mode: str, clock: list[float]) -> None:
    server = Server(command("waiting"), command("rejected"))
    pos = make(mode, POS, server)
    answer = await result(pos.commands.wait_for("c1", timeout=21.5))
    assert answer["status"] == "rejected"
    assert [request.url.query for request in server.requests] == [b"wait=20", b"wait=20"]
    assert server.requests[0].extensions["timeout"]["read"] == 50


@pytest.mark.anyio
async def test_wait_for_gives_up(mode: str, clock: list[float]) -> None:
    server = Server(command("waiting"))
    pos = make(mode, POS, server)
    answer = await result(pos.commands.wait_for({"id": "c1"}, timeout=2.5))
    assert answer["status"] == "waiting" and clock[0] == 2.5
    queries = [request.url.query for request in server.requests]
    assert queries == [b"wait=3", b"wait=2", b"wait=1", b""]


@pytest.mark.anyio
async def test_wait_for_without_an_end(mode: str, clock: list[float]) -> None:
    server = Server(command("done"))
    answer = await result(make(mode, POS, server).commands.wait_for("c1", timeout=inf))
    assert answer["status"] == "done"
    assert server.requests[0].url.query == b"wait=20"


@pytest.mark.anyio
async def test_photo_and_error_body(mode: str) -> None:
    missing = {"error": "too few", "code": "out_of_stock", "items": [{"product_id": "p"}]}
    server = Server(reply(200, content=b"\xff\xd8"), reply(409, missing))
    pos = make(mode, POS, server)
    assert await result(pos.products.photo("p")) == b"\xff\xd8"
    with pytest.raises(HyzmatError) as caught:
        await result(pos.orders.create(shop_id="s", external_ref="7", lines=[]))
    error = caught.value
    assert (error.status, error.code, error.message) == (409, "out_of_stock", "too few")
    assert error.body == missing
    assert pickle.loads(pickle.dumps(error)).body == missing


def test_the_key_stays_hidden() -> None:
    assert "top-secret" not in repr(vars(HyzmatPos("top-secret"))) + repr(HyzmatPos("top-secret"))


def test_webhooks(monkeypatch: pytest.MonkeyPatch) -> None:
    vector = next(vector for vector in VECTORS["vectors"] if vector["valid"])
    monkeypatch.setattr("hyzmat_core._webhook.time.time", lambda: float(vector["now"]))
    names = VECTORS["header_names"]
    headers = {names["timestamp"]: vector["timestamp"], names["signature"]: vector["signature"]}
    body = vector["body"]
    assert verify_webhook(body, headers, vector["secret"]) == json.loads(body)
    with pytest.raises(HyzmatError, match="signature"):
        verify_webhook(body + " ", headers, vector["secret"])


def test_every_event_has_a_type() -> None:
    from typing import get_args, get_type_hints

    from hyzmat_pos.types import WebhookEvent

    names: list[str] = []
    for kind in get_args(WebhookEvent):
        hints = get_type_hints(kind)
        assert set(hints) == {"event", "sequence", "created_at", "shop_id", "origin", "data"}
        names += get_args(hints["event"])
    assert sorted(names) == sorted(load_spec("pos")["webhooks"])


def picture() -> bytes:
    def part(name: bytes, data: bytes) -> bytes:
        total = struct.pack(">I", zlib.crc32(name + data))
        return struct.pack(">I", len(data)) + name + data + total

    head = part(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0))
    rows = part(b"IDAT", zlib.compress(b"\0\xc8\x14\x14"))
    return b"\x89PNG\r\n\x1a\n" + head + rows + part(b"IEND", b"")


@pytest.mark.skipif(not FOLDER, reason="needs the real server")
@pytest.mark.anyio
async def test_a_small_web_shop_against_the_real_server(mode: str) -> None:
    config = json.loads(Path(FOLDER or "", "pos.json").read_text("utf-8"))
    cls, http = (POS[0], httpx.Client()) if mode == "sync" else (POS[1], httpx.AsyncClient())
    pos = cls(config["key"], base_url=config["url"], http_client=http)  # type: ignore[arg-type]
    mark = f"py-{uuid4().hex[:8]}"

    async def done(sent: object) -> dict:
        now = await result(pos.commands.wait_for(await result(sent)))
        assert now["status"] == "done", now["problem"]
        return now

    assert (await result(pos.me()))["mode"] == "test"
    shop_id = (await result(pos.shops.list()))[0]["id"]
    await result(pos.sandbox.set_till(is_online=True, orders="accept"))
    cursor = (await result(pos.changes.list()))["next_cursor"]

    # A product, found again by our own id.
    product = {"shop_id": shop_id, "name": f"Çaý {mark}", "sku": mark, "external_id": mark}
    id = (await done(pos.products.create(**product, price_minor=2500)))["target"]["id"]
    assert (await result(pos.products.get(id)))["price_minor"] == 2500
    links = await collect(pos.links.iterate(resource="product", external_id=mark))
    assert [link["id"] for link in links] == [id]

    # A price, and one that somebody else changed first.
    seen = {"price_minor": 2500}
    await done(pos.products.update(id, price_minor=2600, expected=seen))
    late = await result(pos.products.update(id, price_minor=2700, expected=seen))
    late = await result(pos.commands.wait_for(late))
    assert (late["status"], late["problem"]["code"]) == ("rejected", "catalog_edit_conflict")

    # Goods come in, one is ordered, more than there is cannot be.
    await done(pos.stock.move(shop_id=shop_id, product_id=id, qty_milli=3000, reason="found"))
    lines = [{"product_id": id, "qty_milli": 1000}]
    order = await done(pos.orders.create(shop_id=shop_id, external_ref=mark, lines=lines))
    placed = await result(pos.orders.get(order["target"]["id"]))
    assert (placed["state"], placed["total_minor"]) == ("accepted", 2600)
    assert (await result(pos.stock.get(id)))["available_milli"] == 2000
    lines = [{"product_id": id, "qty_milli": 9000}]
    with pytest.raises(HyzmatError) as caught:
        await result(pos.orders.create(shop_id=shop_id, external_ref=f"{mark}-2", lines=lines))
    assert caught.value.code == "out_of_stock" and caught.value.body
    assert caught.value.body["items"][0]["available_milli"] == 2000
    await done(pos.orders.cancel(order["target"]["id"], reason="Gerek däl"))

    # The till is off for a while.
    await result(pos.sandbox.set_till(is_online=False, orders="accept"))
    waiting = await result(pos.products.update(id, detail="Täze"))
    waiting = await result(pos.commands.wait_for(waiting, timeout=1))
    assert waiting["status"] == "waiting"
    await result(pos.sandbox.set_till(is_online=True, orders="accept"))
    await done(pos.commands.get(waiting["id"]))
    await done(pos.products.update(id, detail=None))
    assert (await result(pos.products.get(id)))["detail"] is None

    # A picture, and a sale at the till.
    await done(pos.products.set_photo(id, picture(), content_type="image/png"))
    assert len(await result(pos.products.photo(id))) > 100
    lines = [{"product_id": id, "qty_milli": 1000}]
    sale = await result(pos.sandbox.sale(shop_id=shop_id, lines=lines))
    assert sale["total_minor"] == 2600

    # Everything of it is in the changes, with who asked for it.
    events = []
    more = True
    while more:
        page = await result(pos.changes.list(cursor=cursor, limit=2))
        for change in page["data"]:
            if change["id"] in (id, sale["id"]):
                events.append((change["event"], (change["origin"] or {}).get("app")))
        cursor, more = page["next_cursor"], page["has_more"]
    assert ("sale.created", None) in events
    assert any(event.startswith("product.") and app == "mi" for event, app in events)
    assert len(await collect(pos.products.iterate(limit=1))) >= 1
    with pytest.raises(HyzmatError) as caught:
        await result(pos.products.get(shop_id))
    assert (caught.value.status, caught.value.code) == (404, "not_found")
    await result(http.close() if mode == "sync" else http.aclose())  # type: ignore[union-attr]
