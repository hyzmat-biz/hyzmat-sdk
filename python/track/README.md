# hyzmat-track

The official Python SDK for [Hyzmat Track](https://docs.hyzmat.biz/track): send events and releases
from your server, read statistics and watch your websites. Python 3.10+, typed, sync and async.

```bash
pip install hyzmat-track
# or
uv add hyzmat-track
```

## Quick start

Make a secret key (`htk_…`) on the project's Keys page and set `HYZMAT_TRACK_KEY` to it (or pass
`HyzmatTrack("your key")`). Use it on your server only.

```python
from hyzmat_track import HyzmatTrack

track = HyzmatTrack()
track.events.send({"name": "order_paid", "props": {"total": 250}})
print(track.stats.online()["data"]["total"])
```

The same with asyncio:

```python
import asyncio

from hyzmat_track import AsyncHyzmatTrack


async def main() -> None:
    async with AsyncHyzmatTrack() as track:
        await track.events.send({"name": "order_paid", "props": {"total": 250}})
        print((await track.stats.online())["data"]["total"])


asyncio.run(main())
```

## Statistics and monitors

Answers are typed `dict`s. Every answer of `stats` has `range`, `persistentIds` and `data`. `from` is
a Python keyword, so the argument is `from_`.

```python
visits = track.stats.overview(range="custom", from_="2026-12-01", to="2026-12-22", country="TM")
print(visits["data"]["current"]["visitors"])

pages = track.stats.breakdown(dim="page", range="7d")["data"]["rows"]

monitor = track.monitors.create(name="Website", url="https://example.com", interval_secs=300)
for incident in track.monitors.incidents(monitor["id"]):
    print(incident["started_at"], incident["cause"])
```

Also: `releases.create`, `stats.active/props/retention/versions/releases/installs/hours/online`,
`monitors.list/get/update/delete/checks`. In `monitors.update`, `keyword=None` or
`alert_webhook_url=None` clears the value.

## Errors

Everything that goes wrong raises `HyzmatError` with `status`, `code` and `message`.

```python
from hyzmat_track import HyzmatError

try:
    track.events.send({"name": "order_paid"})
except HyzmatError as error:
    print(error.status, error.code, error.message)
```

Network errors and timeouts have status `0` and code `network` or `timeout`.

Safe requests are retried twice after network errors and 408, 429, 500, 502, 503 and 504, waiting
as long as `Retry-After` says. `POST` and `PATCH` requests, such as `events.send`, are never sent
again by themselves.

Options: `HyzmatTrack(key, base_url=…, timeout=30.0, max_retries=2, http_client=httpx.Client(…))`.

## Webhooks

A monitor with an `alert_webhook_url` sends `monitor.down` and `monitor.up` there. Keep its
`alert_webhook_secret` (`monitors.create` and `monitors.get` answer it to keys with the `monitors`
scope). Then check every delivery with the raw body, before you trust it. This is FastAPI; Flask and
Django work the same.

```python
import os

from fastapi import FastAPI, Request, Response
from hyzmat_track import HyzmatError, verify_webhook

app = FastAPI()


@app.post("/webhooks/track")
async def track_webhook(request: Request) -> Response:
    try:
        event = verify_webhook(
            await request.body(), request.headers, os.environ["HYZMAT_WEBHOOK_SECRET"]
        )
    except HyzmatError:
        return Response(status_code=400)
    if event["event"] == "monitor.down":
        print(event["data"]["monitor"]["name"], event["data"]["incident"]["cause"])
    return Response(status_code=200)
```

Docs: https://docs.hyzmat.biz/track · Source: https://github.com/hyzmat-biz/hyzmat-sdk · MIT
