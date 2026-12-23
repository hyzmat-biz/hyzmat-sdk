# hyzmat-pos

The official Python SDK for [Hyzmat POS](https://docs.hyzmat.biz/pos): read and change products,
stock, sales, customers and online orders of shops. Python 3.10+, typed, sync and async.

```bash
pip install hyzmat-pos
# or
uv add hyzmat-pos
```

## Quick start

Set `HYZMAT_POS_KEY` to your API key (or pass `HyzmatPos("your key")`).

```python
from hyzmat_pos import HyzmatPos

pos = HyzmatPos()
shop = pos.shops.list()[0]
command = pos.products.create(shop_id=shop["id"], name="Gök çaý", price_minor=2500)

done = pos.commands.wait_for(command)
if done["status"] == "done":
    print("In the shop:", done["target"]["id"])
else:
    print(done["status"], done["problem"])
```

The till in the shop decides, so every change is a `Command`. `wait_for` asks until the till has
answered: `done`, `rejected` or `expired`. After its time (60 s) the command may still be `waiting`:
the till is off and does it when it is back.

Money is in `*_minor` (1/100 manat), quantities are in `*_milli` (1000 is one piece or one kilogram).

Every change has its own `Idempotency-Key`, so a retry never does it twice. Pass your own to make a
whole job safe to repeat: `idempotency_key="price-list-42"`.

In an update, a field you leave out stays as it is and `None` empties it:
`pos.products.update(id, price_minor=2600, brand=None)`.

A key that starts with `hzp_test_` talks to a sandbox with a simulated till. `pos.sandbox` turns it
off and on and sells things.

The same with asyncio: `async with AsyncHyzmatPos() as pos:` and `await` before every call.

## Take an online order

```python
from hyzmat_pos import HyzmatError

try:
    command = pos.orders.create(
        shop_id=shop_id,
        external_ref="web-1042",
        customer_name="Aman",
        customer_phone="+99361234567",
        lines=[{"product_id": product_id, "qty_milli": 2000}],
    )
    print("The goods are kept:", command["target"]["id"])
except HyzmatError as error:
    if error.code != "out_of_stock":
        raise
    print("Too few:", error.body and error.body["items"])
```

The shop accepts the order at the till. Follow it with the events `order.changed` or with
`pos.orders.get(id)`.

## Lists

`list` returns one page, `iterate` walks all of them. Answers are typed `dict`s. `from` is a Python
keyword, so the argument is `from_`.

```python
for sale in pos.sales.iterate(shop_id=shop_id, from_="2026-12-01T00:00:00Z"):
    print(sale["completed_at"], sale["total_minor"])
```

## Follow the shop

By webhook. Create one (`pos.webhooks.create(url=…)`) and keep the `secret` of the answer. Check
every delivery with the raw body, before you trust it. This is FastAPI; Flask and Django work the
same.

```python
import os

from fastapi import FastAPI, Request, Response
from hyzmat_pos import HyzmatError, verify_webhook

app = FastAPI()


@app.post("/webhooks/pos")
async def pos_webhook(request: Request) -> Response:
    try:
        event = verify_webhook(
            await request.body(), request.headers, os.environ["HYZMAT_WEBHOOK_SECRET"]
        )
    except HyzmatError:
        return Response(status_code=400)
    if event["event"] == "stock.changed":
        print(event["data"]["product_id"], event["data"]["available_milli"])
    return Response(status_code=200)
```

Or ask for the changes. Keep the cursor and go on from there:

```python
page = pos.changes.list(cursor=cursor)
for change in page["data"]:
    print(change["event"], change["id"], change["origin"])
cursor = page["next_cursor"]  # save it; ask again at once while page["has_more"]
```

`origin` is the program that asked for the change. Skip your own.

## Errors

Everything that goes wrong raises `HyzmatError` with `status`, `code`, `message` and `body`, the
whole answer. Network errors and timeouts have status `0` and code `network` or `timeout`.

Safe requests are retried twice after network errors and 408, 429, 500, 502, 503 and 504, waiting
as long as `Retry-After` says.

Options: `HyzmatPos(key, base_url=…, timeout=30.0, max_retries=2, http_client=httpx.Client(…))`.

Docs: https://docs.hyzmat.biz/pos · Source: https://github.com/hyzmat-biz/hyzmat-sdk · MIT
