from __future__ import annotations

import builtins
import os
from asyncio import Lock
from collections.abc import Mapping, Sequence
from types import TracebackType
from typing import Any
from uuid import uuid4

import httpx
from hyzmat_core import UNSET, AsyncCore, HyzmatError, Settings, Unset, compact, seg

from ._version import __version__
from .types import (
    AssetCheckResult,
    Build,
    BuildsPage,
    CreatedGroup,
    Distribution,
    HaltResult,
    Localized,
    Platform,
    PublishPlatform,
    PushKind,
    PushSendResult,
    PushText,
    RolloutResult,
    Segment,
    SigningKeyResult,
    TokenInfo,
    UpdateRow,
    VersionInfo,
    VersionPolicyResult,
)

BASE_URL = "https://ota.hyzmat.biz/api"


class AsyncApp:
    """Finds the app: the `app` option, else the app of the token, asked once."""

    def __init__(self, core: AsyncCore, app: str | None) -> None:
        self._core = core
        self._slug = app
        self._lock = Lock()

    async def slug(self) -> str:
        if self._slug is None:
            async with self._lock:
                if self._slug is None:
                    info: TokenInfo = await self._core.call("GET", "/publish/whoami")
                    if not info.get("app"):
                        raise HyzmatError(
                            0,
                            "app_required",
                            "This token has no app: pass app=... or set HYZMAT_OTA_APP.",
                        )
                    self._slug = info["app"]
        return self._slug or ""

    async def path(self, rest: str) -> str:
        return f"/publish/{seg(await self.slug())}{rest}"


class AsyncResource:
    def __init__(self, core: AsyncCore, app: AsyncApp) -> None:
        self._core = core
        self._app = app


class AsyncUpdates(AsyncResource):
    """Publish and control over-the-air updates."""

    async def list(
        self, *, channel: str | None = None, limit: int | None = None
    ) -> builtins.list[UpdateRow]:
        """List updates, the newest first."""
        return await self._core.call(
            "GET",
            await self._app.path("/updates"),
            query={"channel": channel, "limit": limit},
        )

    async def publish(
        self,
        *,
        channel: str,
        platforms: Sequence[PublishPlatform],
        expoClient: Mapping[str, Any] | None = None,
        message: str | None = None,
        gitCommit: str | None = None,
        rolloutPct: int | None = None,
        critical: bool | None = None,
        releaseNotes: Localized | None = None,
        notify: bool | None = None,
    ) -> CreatedGroup:
        """Publish an update: a new signed update on a channel. Upload every file first.

        It is never retried: each success makes a new update. `notify` sends a silent push to
        devices that are offline (default: on when `critical`).
        """
        return await self._core.call(
            "POST",
            await self._app.path("/updates"),
            body=compact(
                {
                    "channel": channel,
                    "platforms": platforms,
                    "expoClient": expoClient,
                    "message": message,
                    "gitCommit": gitCommit,
                    "rolloutPct": rolloutPct,
                    "critical": critical,
                    "releaseNotes": releaseNotes,
                    "notify": notify,
                }
            ),
        )

    async def promote(
        self, *, groupId: str, toChannel: str, notify: bool | None = None
    ) -> CreatedGroup:
        """Copy an update to another channel."""
        return await self._core.call(
            "POST",
            await self._app.path("/promote"),
            body=compact({"groupId": groupId, "toChannel": toChannel, "notify": notify}),
        )

    async def rollback(
        self,
        *,
        channel: str,
        toGroupId: str | None = None,
        embedded: bool | None = None,
        notify: bool | None = None,
    ) -> CreatedGroup:
        """Roll a channel back to an older update, or to the bundle inside the app.

        Give either `toGroupId` or `embedded=True`, never both. Devices on Expo SDK 46 to 48
        cannot go back to the embedded bundle.
        """
        return await self._core.call(
            "POST",
            await self._app.path("/rollback"),
            body=compact(
                {
                    "channel": channel,
                    "toGroupId": toGroupId,
                    "embedded": embedded,
                    "notify": notify,
                }
            ),
        )

    async def rollout(self, *, groupId: str, pct: int) -> RolloutResult:
        """Raise the rollout percent. It can only go up."""
        return await self._core.call(
            "POST", await self._app.path("/rollout"), body={"groupId": groupId, "pct": pct}
        )

    async def halt(
        self, *, groupId: str, reason: str | None = None, notify: bool | None = None
    ) -> HaltResult:
        """Stop a bad update and move devices back to the one before it."""
        return await self._core.call(
            "POST",
            await self._app.path("/halt"),
            body=compact({"groupId": groupId, "reason": reason, "notify": notify}),
        )


class AsyncAssets(AsyncResource):
    """The files of updates and APK builds."""

    async def check(self, hashes: Sequence[str]) -> AssetCheckResult:
        """Find files to upload: send their hashes, get back the ones the server lacks."""
        return await self._core.call(
            "POST",
            await self._app.path("/assets/check"),
            body={"assets": [{"hash": hash} for hash in hashes]},
        )

    async def upload(
        self, hash: str, data: bytes, *, ext: str | None = None, type: str | None = None
    ) -> None:
        """Upload a file. `hash` is its SHA-256, base64url without padding.

        `ext` is the extension with the dot, `type` the content type. Uploading the same file
        again is safe.
        """
        await self._core.call(
            "PUT",
            f"/publish/assets/{seg(hash)}",
            query={"ext": ext, "type": type},
            content=data,
            headers={"Content-Type": "application/octet-stream"},
        )


class AsyncBuilds(AsyncResource):
    """Store and APK builds of the app."""

    async def list(self) -> BuildsPage:
        """List app builds, and the version policy per platform and store."""
        return await self._core.call("GET", await self._app.path("/builds"))

    async def add(
        self,
        *,
        platform: Platform,
        distribution: Distribution,
        version: str,
        buildNumber: int,
        runtimeVersion: str | None = None,
        storeUrl: str | None = None,
        apkHash: str | None = None,
        notes: Localized | None = None,
        min: bool | None = None,
    ) -> Build:
        """Register a build. For an APK, upload the file first.

        `storeUrl` is required unless `distribution` is `sideload`, which needs `apkHash`.
        `min=True` also makes it the minimum.
        """
        return await self._core.call(
            "POST",
            await self._app.path("/builds"),
            body=compact(
                {
                    "platform": platform,
                    "distribution": distribution,
                    "version": version,
                    "buildNumber": buildNumber,
                    "runtimeVersion": runtimeVersion,
                    "storeUrl": storeUrl,
                    "apkHash": apkHash,
                    "notes": notes,
                    "min": min,
                }
            ),
        )


class AsyncVersions(AsyncResource):
    """Which build apps should or must have."""

    async def set_policy(
        self,
        *,
        platform: Platform,
        distribution: Distribution,
        latestBuildId: int | Unset | None = UNSET,
        minBuildNumber: int | None = None,
        preview: bool = False,
    ) -> VersionPolicyResult:
        """Set the latest and minimum build. Apps older than `minBuildNumber` must update.

        Leave `latestBuildId` out to keep it; `None` means no latest build. With `preview=True`
        nothing changes and only `affected` is returned.
        """
        body = compact(
            {
                "platform": platform,
                "distribution": distribution,
                "minBuildNumber": minBuildNumber,
            }
        )
        if latestBuildId is not UNSET:
            body["latestBuildId"] = latestBuildId
        return await self._core.call(
            "PUT",
            await self._app.path("/version-policy"),
            query={"preview": "1" if preview else None},
            body=body,
        )

    async def get(
        self, *, platform: Platform, build: int, dist: Distribution | None = None
    ) -> VersionInfo:
        """Is a newer app build out? `build` is the installed build number."""
        app = seg(await self._app.slug())
        return await self._core.call(
            "GET",
            f"/ota/{app}/version",
            query={"platform": platform, "dist": dist, "build": build},
        )


class AsyncSigning(AsyncResource):
    """The key that signs updates."""

    async def set(
        self,
        *,
        privateKeyPem: str,
        publicKeyPem: str,
        certificatePem: str,
        keyId: str | None = None,
    ) -> SigningKeyResult:
        """Upload the signing key. The private key is stored encrypted and never returned."""
        return await self._core.call(
            "PUT",
            await self._app.path("/signing"),
            body=compact(
                {
                    "privateKeyPem": privateKeyPem,
                    "publicKeyPem": publicKeyPem,
                    "certificatePem": certificatePem,
                    "keyId": keyId,
                }
            ),
        )


class AsyncPush(AsyncResource):
    """Push notifications."""

    async def send(
        self,
        *,
        kind: PushKind,
        app: str | None = None,
        title: PushText | None = None,
        body: PushText | None = None,
        data: Mapping[str, str] | None = None,
        imageUrl: str | None = None,
        deepLink: str | None = None,
        segment: Segment | None = None,
        clientIds: Sequence[str] | None = None,
        sendAt: str | None = None,
        collapseId: str | None = None,
        ttlS: int | None = None,
        urgent: bool | None = None,
        marketing: bool | None = None,
        idempotency_key: str | None = None,
    ) -> PushSendResult:
        """Send a push notification to the devices of one app.

        `app` defaults to the app of the client. Title at most 100 characters, body at most 1000,
        the whole payload at most 3800 bytes.

        An `Idempotency-Key` is created for you, so a retry never sends twice. Pass your own
        `idempotency_key` to stay safe across restarts of your program.
        """
        return await self._core.call(
            "POST",
            "/push/send",
            body=compact(
                {
                    "app": app or await self._app.slug(),
                    "kind": kind,
                    "title": title,
                    "body": body,
                    "data": data,
                    "imageUrl": imageUrl,
                    "deepLink": deepLink,
                    "segment": segment,
                    "clientIds": clientIds,
                    "sendAt": sendAt,
                    "collapseId": collapseId,
                    "ttlS": ttlS,
                    "urgent": urgent,
                    "marketing": marketing,
                }
            ),
            headers={"Idempotency-Key": idempotency_key or str(uuid4())},
        )


class AsyncHyzmatOta:
    """The Hyzmat OTA client, for your publish scripts and your server.

    `key` is an API token from the dashboard; without it `HYZMAT_OTA_TOKEN` is read. `app` is the
    app slug; without it `HYZMAT_OTA_APP` is read, else the app of the token is used. `timeout`
    is in seconds, `max_retries` is how often a safe request is tried again. Pass `http_client`
    to set proxies or transports; you then close it yourself.
    """

    def __init__(
        self,
        key: str | None = None,
        *,
        app: str | None = None,
        base_url: str = BASE_URL,
        timeout: float = 30.0,
        max_retries: int = 2,
        http_client: httpx.AsyncClient | None = None,
    ) -> None:
        settings = Settings(
            service="ota",
            version=__version__,
            env="HYZMAT_OTA_TOKEN",
            key=key,
            base_url=base_url,
            timeout=timeout,
            max_retries=max_retries,
        )
        self._core = AsyncCore(settings, http_client)
        of = AsyncApp(self._core, app or os.environ.get("HYZMAT_OTA_APP") or None)
        self.updates = AsyncUpdates(self._core, of)
        self.assets = AsyncAssets(self._core, of)
        self.builds = AsyncBuilds(self._core, of)
        self.versions = AsyncVersions(self._core, of)
        self.signing = AsyncSigning(self._core, of)
        self.push = AsyncPush(self._core, of)

    async def whoami(self) -> TokenInfo:
        """Show the token: its name, app and scopes."""
        return await self._core.call("GET", "/publish/whoami")

    async def close(self) -> None:
        """Closes the connections, unless you passed your own `http_client`."""
        await self._core.close()

    async def __aenter__(self) -> AsyncHyzmatOta:
        return self

    async def __aexit__(
        self,
        exc_type: type[BaseException] | None,
        exc: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        await self.close()

    def __repr__(self) -> str:
        return f"{type(self).__name__}(base_url={self._core.settings.base_url!r})"
