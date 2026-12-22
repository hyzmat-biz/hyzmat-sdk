from __future__ import annotations

import builtins
from collections.abc import Mapping, Sequence
from types import TracebackType
from typing import Literal

import httpx
from hyzmat_core import UNSET, AsyncCore, Settings, Unset, compact, seg
from typing_extensions import Unpack

from ._version import __version__
from .types import (
    Accepted,
    ActiveStats,
    AppPlatform,
    BreakdownStats,
    Checks,
    ChecksRange,
    Dimension,
    HoursStats,
    HttpMethod,
    Incident,
    InstallsStats,
    Interval,
    Monitor,
    MonitorDetail,
    OnlineStats,
    OverviewStats,
    Platform,
    PropsStats,
    RangePreset,
    Release,
    ReleasesStats,
    RetentionStats,
    ServerEvent,
    StatsFilters,
    VersionsStats,
)

BASE_URL = "https://track.hyzmat.biz/api/v1"


class AsyncEventsResource:
    """Events from your server."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def send(self, events: ServerEvent | Sequence[ServerEvent]) -> Accepted:
        """Send one event or a list of up to 50. One invalid event refuses them all.

        Needs a key with the `ingest` scope. It is not sent again by itself, so nothing is
        counted twice.
        """
        batch = [events] if isinstance(events, Mapping) else list(events)
        return await self._core.call("POST", "/events", body={"events": batch})


class AsyncReleasesResource:
    """The builds of your app."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def create(
        self,
        *,
        platform: AppPlatform,
        version: str,
        build: str | None = None,
        released_at: str | None = None,
        notes: str | None = None,
    ) -> Release:
        """Report a release.

        The same platform, version and build again updates it. Needs the `ingest` scope.
        """
        return await self._core.call(
            "POST",
            "/releases",
            body=compact(
                {
                    "platform": platform,
                    "version": version,
                    "build": build,
                    "released_at": released_at,
                    "notes": notes,
                }
            ),
        )


class AsyncStatsResource:
    """The numbers of the project. Needs a key with the `read` scope."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def overview(
        self,
        *,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
        event: str | None = None,
        **filters: Unpack[StatsFilters],
    ) -> OverviewStats:
        """Visitors, visits, views and duration with the previous period and series.

        `from_` and `to` are the first and last day, with `range="custom"`.
        Filters keep only matching rows: `page`, `referrer`, `channel`, `utm_source`,
        `utm_medium`, `utm_campaign`, `country`, `region`, `city`, `browser`, `os`, `device`,
        `screen`, `app_version`.
        """
        return await self._core.call(
            "GET",
            "/stats/overview",
            query={
                "range": range,
                "from": from_,
                "to": to,
                "platform": platform,
                "event": event,
                **filters,
            },
        )

    async def active(
        self,
        *,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
    ) -> ActiveStats:
        """Daily, weekly and monthly active visitors.

        `from_` and `to` are the first and last day, with `range="custom"`.
        """
        return await self._core.call(
            "GET",
            "/stats/active",
            query={"range": range, "from": from_, "to": to, "platform": platform},
        )

    async def breakdown(
        self,
        *,
        dim: Dimension,
        count: Literal["visits"] | None = None,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
        event: str | None = None,
        **filters: Unpack[StatsFilters],
    ) -> BreakdownStats:
        """Top values of one dimension `dim`, counted by views, or with `count="visits"` by visits.

        `from_` and `to` are the first and last day, with `range="custom"`.
        Filters keep only matching rows: `page`, `referrer`, `channel`, `utm_source`,
        `utm_medium`, `utm_campaign`, `country`, `region`, `city`, `browser`, `os`, `device`,
        `screen`, `app_version`.
        """
        return await self._core.call(
            "GET",
            "/stats/breakdown",
            query={
                "dim": dim,
                "count": count,
                "range": range,
                "from": from_,
                "to": to,
                "platform": platform,
                "event": event,
                **filters,
            },
        )

    async def props(
        self,
        *,
        event: str,
        prop: str | None = None,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
        **filters: Unpack[StatsFilters],
    ) -> PropsStats:
        """The property keys of an event, or with `prop` the top values of one key.

        `from_` and `to` are the first and last day, with `range="custom"`.
        Filters keep only matching rows: `page`, `referrer`, `channel`, `utm_source`,
        `utm_medium`, `utm_campaign`, `country`, `region`, `city`, `browser`, `os`, `device`,
        `screen`, `app_version`.
        """
        return await self._core.call(
            "GET",
            "/stats/props",
            query={
                "event": event,
                "prop": prop,
                "range": range,
                "from": from_,
                "to": to,
                "platform": platform,
                **filters,
            },
        )

    async def retention(
        self,
        *,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
    ) -> RetentionStats:
        """Weekly cohorts ending at the range's last day.

        `from_` and `to` are the first and last day, with `range="custom"`.
        """
        return await self._core.call(
            "GET",
            "/stats/retention",
            query={"range": range, "from": from_, "to": to, "platform": platform},
        )

    async def versions(
        self,
        *,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
    ) -> VersionsStats:
        """App version share now and per day.

        `from_` and `to` are the first and last day, with `range="custom"`.
        """
        return await self._core.call(
            "GET",
            "/stats/versions",
            query={"range": range, "from": from_, "to": to, "platform": platform},
        )

    async def releases(
        self,
        *,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
    ) -> ReleasesStats:
        """The latest releases with each version's visitors and share over the range.

        `from_` and `to` are the first and last day, with `range="custom"`.
        """
        return await self._core.call(
            "GET",
            "/stats/releases",
            query={"range": range, "from": from_, "to": to, "platform": platform},
        )

    async def installs(
        self,
        *,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
    ) -> InstallsStats:
        """Installs, upgrades and downloads by time and by store.

        `from_` and `to` are the first and last day, with `range="custom"`.
        """
        return await self._core.call(
            "GET",
            "/stats/installs",
            query={"range": range, "from": from_, "to": to, "platform": platform},
        )

    async def hours(
        self,
        *,
        range: RangePreset | None = None,
        from_: str | None = None,
        to: str | None = None,
        platform: Platform | None = None,
        event: str | None = None,
        **filters: Unpack[StatsFilters],
    ) -> HoursStats:
        """Visits by weekday and start hour in the project's time zone.

        `from_` and `to` are the first and last day, with `range="custom"`.
        Filters keep only matching rows: `page`, `referrer`, `channel`, `utm_source`,
        `utm_medium`, `utm_campaign`, `country`, `region`, `city`, `browser`, `os`, `device`,
        `screen`, `app_version`.
        """
        return await self._core.call(
            "GET",
            "/stats/hours",
            query={
                "range": range,
                "from": from_,
                "to": to,
                "platform": platform,
                "event": event,
                **filters,
            },
        )

    async def online(self) -> OnlineStats:
        """Visitors seen in the last 5 minutes. Never cached."""
        return await self._core.call("GET", "/stats/online")


class AsyncMonitorsResource:
    """Addresses that are checked for you. Changes need a key with the `monitors` scope."""

    def __init__(self, core: AsyncCore) -> None:
        self._core = core

    async def list(self, *, limit: int | None = None) -> builtins.list[Monitor]:
        """Every monitor of the project."""
        answer = await self._core.call("GET", "/monitors", query={"limit": limit})
        return answer["data"]

    async def create(
        self,
        *,
        name: str,
        url: str,
        method: HttpMethod | None = None,
        interval_secs: Interval | None = None,
        timeout_ms: int | None = None,
        expect_status: str | None = None,
        keyword: str | None = None,
        paused: bool | None = None,
        on_status_page: bool | None = None,
        alert_sms: bool | None = None,
        alert_webhook_url: str | None = None,
    ) -> MonitorDetail:
        """Add a monitor.

        `url` is a public http or https address. `keyword` is text the page must contain (GET
        only). With `alert_webhook_url` the answer holds the `alert_webhook_secret` for
        `verify_webhook`. Invalid fields raise codes such as `monitor_url`, `monitor_blocked` or
        `monitors_limit`.
        """
        return await self._core.call(
            "POST",
            "/monitors",
            body=compact(
                {
                    "name": name,
                    "url": url,
                    "method": method,
                    "interval_secs": interval_secs,
                    "timeout_ms": timeout_ms,
                    "expect_status": expect_status,
                    "keyword": keyword,
                    "paused": paused,
                    "on_status_page": on_status_page,
                    "alert_sms": alert_sms,
                    "alert_webhook_url": alert_webhook_url,
                }
            ),
        )

    async def get(self, id: str) -> MonitorDetail:
        """Get a monitor."""
        return await self._core.call("GET", f"/monitors/{seg(id)}")

    async def update(
        self,
        id: str,
        *,
        name: str | None = None,
        url: str | None = None,
        method: HttpMethod | None = None,
        interval_secs: Interval | None = None,
        timeout_ms: int | None = None,
        expect_status: str | None = None,
        keyword: str | Unset | None = UNSET,
        paused: bool | None = None,
        on_status_page: bool | None = None,
        alert_sms: bool | None = None,
        alert_webhook_url: str | Unset | None = UNSET,
    ) -> MonitorDetail:
        """Change a monitor: send only what changes.

        `keyword=None` or `alert_webhook_url=None` clears the value. Pausing or a new address
        starts the history of outages over.
        """
        changes = compact(
            {
                "name": name,
                "url": url,
                "method": method,
                "interval_secs": interval_secs,
                "timeout_ms": timeout_ms,
                "expect_status": expect_status,
                "paused": paused,
                "on_status_page": on_status_page,
                "alert_sms": alert_sms,
            }
        )
        if keyword is not UNSET:
            changes["keyword"] = keyword
        if alert_webhook_url is not UNSET:
            changes["alert_webhook_url"] = alert_webhook_url
        return await self._core.call("PATCH", f"/monitors/{seg(id)}", body=changes)

    async def delete(self, id: str) -> None:
        """Delete a monitor and its history."""
        await self._core.call("DELETE", f"/monitors/{seg(id)}")

    async def checks(self, id: str, *, range: ChecksRange | None = None) -> Checks:
        """Response times: buckets of 15 minutes (24h), 2 hours (7d) or a day (30d, 90d)."""
        return await self._core.call("GET", f"/monitors/{seg(id)}/checks", query={"range": range})

    async def incidents(self, id: str, *, limit: int | None = None) -> builtins.list[Incident]:
        """The outages of a monitor, newest first."""
        answer = await self._core.call(
            "GET", f"/monitors/{seg(id)}/incidents", query={"limit": limit}
        )
        return answer["data"]


class AsyncHyzmatTrack:
    """The Hyzmat Track client. Use it on your server only: the key is secret.

    `key` is your secret key (`htk_…`); without it `HYZMAT_TRACK_KEY` is read. `timeout` is in
    seconds, `max_retries` is how often a safe request is tried again. Pass `http_client` to set
    proxies or transports; you then close it yourself.
    """

    def __init__(
        self,
        key: str | None = None,
        *,
        base_url: str = BASE_URL,
        timeout: float = 30.0,
        max_retries: int = 2,
        http_client: httpx.AsyncClient | None = None,
    ) -> None:
        settings = Settings(
            service="track",
            version=__version__,
            env="HYZMAT_TRACK_KEY",
            key=key,
            base_url=base_url,
            timeout=timeout,
            max_retries=max_retries,
        )
        self._core = AsyncCore(settings, http_client)
        self.events = AsyncEventsResource(self._core)
        self.releases = AsyncReleasesResource(self._core)
        self.stats = AsyncStatsResource(self._core)
        self.monitors = AsyncMonitorsResource(self._core)

    async def close(self) -> None:
        """Closes the connections, unless you passed your own `http_client`."""
        await self._core.close()

    async def __aenter__(self) -> AsyncHyzmatTrack:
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
