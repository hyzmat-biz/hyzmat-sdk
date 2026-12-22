# hyzmat-sms

The official Python SDK for the [Hyzmat SMS gateway](https://docs.hyzmat.biz/sms): send and receive
SMS through your own Android phones or the managed pool. Python 3.10+, typed, sync and async.

```bash
pip install hyzmat-sms
# or
uv add hyzmat-sms
```

## Quick start

Set `HYZMAT_SMS_KEY` to your API key (or pass `HyzmatSms("your key")`).

```python
from hyzmat_sms import HyzmatSms

sms = HyzmatSms()
message = sms.messages.send(to="+99361000000", body="Salam!")
print(message["id"], message["status"])
```

The same with asyncio:

```python
import asyncio

from hyzmat_sms import AsyncHyzmatSms


async def main() -> None:
    async with AsyncHyzmatSms() as sms:
        message = await sms.messages.send(to="+99361000000", body="Salam!")
        print(message["id"], message["status"])


asyncio.run(main())
```

## Reading messages

`list` returns one page, `iterate` walks all of them. Answers are typed `dict`s. `from` is a Python
keyword, so the argument is `from_`.

```python
for message in sms.messages.iterate(direction="in", from_="+99361000000"):
    print(message["created_at"], message["body"])
```

Also: `messages.get/cancel/retry`, `devices.list/get`,
`webhooks.list/create/update/delete/test/deliveries`, `queue()` and `stats(days=30)`.

## Errors

Everything that goes wrong raises `HyzmatError` with `status`, `code` and `message`.

```python
from hyzmat_sms import HyzmatError

try:
    sms.messages.send(to="+99361000000", body="Salam!")
except HyzmatError as error:
    if error.code == "quota_exceeded":
        ...
    print(error.status, error.code, error.message)
```

Network errors and timeouts have status `0` and code `network` or `timeout`.

Safe requests are retried twice after network errors and 408, 429, 500, 502, 503 and 504, waiting
as long as `Retry-After` says. `messages.send` adds an `Idempotency-Key`, so a retry never sends
twice; pass `idempotency_key=` (for example your order id) to stay safe across restarts.

Options: `HyzmatSms(key, base_url=…, timeout=30.0, max_retries=2, http_client=httpx.Client(…))`.

## Webhooks

Create one (`sms.webhooks.create(url=…)`) and keep the `secret` of the answer. Then check every
delivery with the raw body, before you trust it. This is FastAPI; Flask and Django work the same.

```python
import os

from fastapi import FastAPI, Request, Response
from hyzmat_sms import HyzmatError, verify_webhook

app = FastAPI()


@app.post("/webhooks/sms")
async def sms_webhook(request: Request) -> Response:
    try:
        event = verify_webhook(
            await request.body(), request.headers, os.environ["HYZMAT_WEBHOOK_SECRET"]
        )
    except HyzmatError:
        return Response(status_code=400)
    if event["event"] == "message.received":
        print(event["data"]["from"], event["data"]["body"])
    return Response(status_code=200)
```

Docs: https://docs.hyzmat.biz/sms · Source: https://github.com/hyzmat-biz/hyzmat-sdk · MIT
