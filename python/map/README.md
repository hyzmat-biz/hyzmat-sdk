# hyzmat-map

The official Python SDK for [Hyzmat Maps](https://docs.hyzmat.biz/map): geocoding, routing, your own
layers, live tracking and geofences for Turkmenistan. Python 3.10+, typed, sync and async.

```bash
pip install hyzmat-map
# or
uv add hyzmat-map
```

## Quick start

Set `HYZMAT_MAP_KEY` to your secret `sk_` key. Use it on your server only.

```python
from hyzmat_map import HyzmatMap

maps = HyzmatMap()
start = maps.geocode(q="Aşgabat", limit=1)["results"][0]
route = maps.route(waypoints=[[start["lon"], start["lat"]], [58.3794, 37.9601]])
print(route["distance_m"], "m,", route["duration_s"], "s")
```

The same with asyncio:

```python
import asyncio

from hyzmat_map import AsyncHyzmatMap


async def main() -> None:
    async with AsyncHyzmatMap() as maps:
        places = await maps.geocode(q="Mary")
        print(places["results"][0]["label"])


asyncio.run(main())
```

Coordinates are `[lon, lat]`, longitude first. The one exception is `near` of `geocode` and
`autocomplete`, which is `"lat,lon"`.

The project of your key is found by itself. To skip that first request, pass `project=` or set
`HYZMAT_MAP_PROJECT`.

## Tracking

```python
asset = maps.assets.create(name="Truck 12")
code = maps.assets.pairing_code(asset["id"])["code"]  # the driver types it into the app

for trip in maps.trips.iterate(asset=asset["id"]):
    print(trip["started_at"], trip["distance_m"])
```

`list` returns one page, `iterate` walks all of them (features, assets, trips, events). `from` is a
Python keyword, so the argument is `from_`; `match` and `import` are `match_trace` and
`features.import_data`.

## Errors

Everything that goes wrong raises `HyzmatError` with `status`, `code` and `message`.

```python
from hyzmat_map import HyzmatError

try:
    maps.route(waypoints=[[58.38, 37.95], [58.40, 37.96]])
except HyzmatError as error:
    if error.code == "no_route":
        ...
    print(error.status, error.code, error.message)
```

Network errors and timeouts have status `0` and code `network` or `timeout`. `GET`, `PUT` and
`DELETE` requests are retried twice after network errors and 408, 429, 500, 502, 503 and 504,
waiting as long as `Retry-After` says. `POST` and `PATCH` are never sent twice.

Options: `HyzmatMap(key, project=…, base_url=…, timeout=30.0, max_retries=2, http_client=…)`.

## Webhooks

Create one (`maps.webhooks.create(url=…)`) and keep the `secret` of the answer. Check every delivery
with the raw body, before you trust it.

```python
from hyzmat_map import HyzmatError, verify_webhook

try:
    event = verify_webhook(raw_body, headers, secret)
except HyzmatError:
    ...  # answer 400
else:
    if event["event"] == "geofence.entered":
        print(event["data"]["asset"], "entered", event["data"]["name"])
```

Docs: https://docs.hyzmat.biz/map · Source: https://github.com/hyzmat-biz/hyzmat-sdk · MIT
