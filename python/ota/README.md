# hyzmat-ota

The official Python SDK for [Hyzmat OTA](https://docs.hyzmat.biz/ota): publish Expo over-the-air
updates, manage builds and send push notifications from your scripts and server. Python 3.10+,
typed, sync and async.

```bash
pip install hyzmat-ota
# or
uv add hyzmat-ota
```

## Quick start

Set `HYZMAT_OTA_TOKEN` to an API token from the dashboard.

```python
from hyzmat_ota import HyzmatOta

ota = HyzmatOta()
ota.push.send(kind="visible", title="Salam!", body="Your order is on the way.")
```

The same with asyncio:

```python
import asyncio

from hyzmat_ota import AsyncHyzmatOta


async def main() -> None:
    async with AsyncHyzmatOta() as ota:
        for update in await ota.updates.list(limit=5):
            print(update["channel"], update["platform"], update["rolloutPct"])


asyncio.run(main())
```

The app is the one of your token. With an account token, pass `HyzmatOta(app="my-app")` or set
`HYZMAT_OTA_APP`. Field names are the API's own, so they are camelCase.

## Publishing

Upload the files, then publish the update that names them by their hashes.

```python
import base64
import hashlib
from pathlib import Path

data = Path("dist/bundle.hbc").read_bytes()
digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).decode().rstrip("=")

if digest in ota.assets.check([digest])["missing"]:
    ota.assets.upload(digest, data, ext=".hbc", type="application/javascript")

group = ota.updates.publish(
    channel="production",
    platforms=[{"platform": "android", "runtimeVersion": "1.0", "launchAsset": {"hash": digest}}],
    rolloutPct=10,
)
ota.updates.rollout(groupId=group["groupId"], pct=100)
```

Also: `updates.promote/rollback/halt`, `builds.list/add`, `versions.set_policy/get`, `signing.set`
and `whoami()`.

## Errors

Everything that goes wrong raises `HyzmatError` with `status`, `code` and `message`.

```python
from hyzmat_ota import HyzmatError

try:
    ota.updates.halt(groupId=group["groupId"], reason="crashes")
except HyzmatError as error:
    print(error.status, error.code, error.message)
```

Network errors and timeouts have status `0` and code `network` or `timeout`. Safe requests are
retried twice after network errors and 408, 429, 500, 502, 503 and 504. `updates.publish` is never
sent twice. `push.send` adds an `Idempotency-Key`, so a retry never sends twice.

Options: `HyzmatOta(token, app=…, base_url=…, timeout=30.0, max_retries=2, http_client=…)`.

Docs: https://docs.hyzmat.biz/ota · Source: https://github.com/hyzmat-biz/hyzmat-sdk · MIT
