"""What the Track API takes and answers. Every type is a plain `dict` at run time."""

from collections.abc import Mapping
from typing import Literal, TypeAlias

from typing_extensions import NotRequired, TypedDict

Platform: TypeAlias = Literal["web", "ios", "android"]
AppPlatform: TypeAlias = Literal["ios", "android"]
RangePreset: TypeAlias = Literal[
    "today",
    "yesterday",
    "24h",
    "7d",
    "30d",
    "90d",
    "this_month",
    "last_month",
    "12m",
    "custom",
]
Dimension: TypeAlias = Literal[
    "page",
    "entry",
    "exit",
    "referrer",
    "channel",
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "country",
    "region",
    "city",
    "browser",
    "os",
    "device",
    "screen",
    "app_version",
    "event",
    "platform",
    "store",
]
HttpMethod: TypeAlias = Literal["GET", "HEAD"]
Interval: TypeAlias = Literal[60, 300, 900, 3600]
MonitorState: TypeAlias = Literal["pending", "up", "down", "paused"]
FailureCause: TypeAlias = Literal[
    "dns", "connect", "tls", "timeout", "status", "keyword", "blocked"
]
ChecksRange: TypeAlias = Literal["24h", "7d", "30d", "90d"]


class ServerEvent(TypedDict):
    """One event from your server."""

    name: str
    ts: NotRequired[int]  # Epoch ms; counted only within the last 24 hours.
    platform: NotRequired[Platform]  # `web` when left out.
    url: NotRequired[str]
    screen: NotRequired[str]
    referrer: NotRequired[str]
    props: NotRequired[Mapping[str, str | float | bool]]
    cid: NotRequired[str]  # Your stable id for this visitor or install. Needs `platform`.
    signed_in: NotRequired[bool]
    app_version: NotRequired[str]
    build: NotRequired[str]
    store: NotRequired[str]
    lang: NotRequired[str]
    os_version: NotRequired[str]
    device: NotRequired[str]
    screen_size: NotRequired[str]  # Width x height, such as `390x844`.
    tz: NotRequired[str]
    ota_id: NotRequired[str]
    ip: NotRequired[str]  # The visitor's address, for the place; never stored.
    user_agent: NotRequired[str]


class Accepted(TypedDict):
    """How many events were taken."""

    accepted: int


class Release(TypedDict):
    """A recorded build of your app."""

    id: int
    platform: AppPlatform
    version: str
    build: str
    source: str
    firstSeenAt: str | None
    releasedAt: str | None
    notes: str | None


class StatsFilters(TypedDict, total=False):
    """Count only the rows that match. Give them as keyword arguments."""

    page: str
    referrer: str
    channel: str
    utm_source: str
    utm_medium: str
    utm_campaign: str
    country: str
    region: str
    city: str
    browser: str
    os: str
    device: str
    screen: str
    app_version: str


StatsRange = TypedDict(
    "StatsRange",
    {
        "preset": RangePreset,
        "from": str,
        "to": str,
        "bucket": Literal["hour", "day", "month"],
        "timezone": str,
    },
)
"""The period an answer covers. Read its first day with `range["from"]`."""


class StatsAnswer(TypedDict):
    """What every answer of `stats` has next to its `data`."""

    range: StatsRange
    # False when visitors are counted without a lasting id: a visitor of two days counts twice.
    persistentIds: bool


class Summary(TypedDict):
    """The totals of a period."""

    visitors: int
    visits: int
    pageviews: int
    bounceRate: float | None
    duration: float | None  # Seconds.


class SeriesPoint(Summary):
    """The totals of one hour, day or month."""

    t: str


class Overview(TypedDict):
    """A period next to the one before it."""

    current: Summary
    previous: Summary
    series: list[SeriesPoint]
    previousSeries: list[SeriesPoint]
    hasEvents: bool


class ActiveDay(TypedDict):
    """The active visitors of one day."""

    day: str
    visitors: int
    newVisitors: int
    sessions: int
    engagedSeconds: float | None


class Active(TypedDict):
    """Daily, weekly and monthly active visitors."""

    day: str
    dau: int
    wau: int
    mau: int
    signedIn: int
    newVisitors: int
    days: list[ActiveDay]


class ValueRow(TypedDict):
    """One value and how often it was seen."""

    value: str
    visitors: int
    count: int


class Breakdown(TypedDict):
    """The top values of one dimension."""

    dim: str
    rows: list[ValueRow]


class PropKey(TypedDict):
    """One property of an event."""

    key: str
    count: int


class PropKeys(TypedDict):
    """The properties of an event."""

    event: str
    keys: list[PropKey]


class PropValues(TypedDict):
    """The top values of one property."""

    event: str
    prop: str
    rows: list[ValueRow]


class Cohort(TypedDict):
    """The visitors who first came in one week, and how many came back."""

    week: str
    visitors: int
    d1: int | None
    d7: int | None
    d30: int | None


class Retention(TypedDict):
    """Who comes back after 1, 7 and 30 days."""

    cohorts: list[Cohort]
    d1: float | None
    d7: float | None
    d30: float | None


class VersionDay(TypedDict):
    """Visitors per version on one day, in the order of `Versions["top"]`."""

    day: str
    counts: list[int]


class VersionShare(TypedDict):
    """The share of one version now."""

    platform: str
    version: str
    visitors: int
    share: float


class Versions(TypedDict):
    """Which app versions people use."""

    top: list[str]
    days: list[VersionDay]
    current: list[VersionShare]


class ReleaseShare(TypedDict):
    """A release with its visitors in the range."""

    platform: AppPlatform
    version: str
    build: str
    source: str
    firstSeenAt: str | None
    releasedAt: str | None
    notes: str | None
    visitors: int
    share: float


class Releases(TypedDict):
    """The latest releases."""

    releases: list[ReleaseShare]


class InstallPoint(TypedDict):
    """Installs of one hour, day or month."""

    t: str
    installs: int
    upgrades: int
    downloads: int


class StoreInstalls(TypedDict):
    """Installs from one store."""

    store: str
    installs: int
    upgrades: int
    downloads: int


class Installs(TypedDict):
    """Installs, upgrades and downloads."""

    installs: int
    upgrades: int
    downloads: int
    series: list[InstallPoint]
    stores: list[StoreInstalls]


class Hours(TypedDict):
    """Visits by weekday (Monday first) and start hour."""

    grid: list[list[int]]


class Online(TypedDict):
    """Visitors seen in the last 5 minutes."""

    total: int
    web: int
    ios: int
    android: int
    signedIn: int
    live: int


class OverviewStats(StatsAnswer):
    """The answer of `stats.overview`."""

    data: Overview


class ActiveStats(StatsAnswer):
    """The answer of `stats.active`."""

    data: Active


class BreakdownStats(StatsAnswer):
    """The answer of `stats.breakdown`."""

    data: Breakdown


class PropsStats(StatsAnswer):
    """The answer of `stats.props`: the keys, or with `prop` the values of that key."""

    data: PropKeys | PropValues


class RetentionStats(StatsAnswer):
    """The answer of `stats.retention`."""

    data: Retention


class VersionsStats(StatsAnswer):
    """The answer of `stats.versions`."""

    data: Versions


class ReleasesStats(StatsAnswer):
    """The answer of `stats.releases`."""

    data: Releases


class InstallsStats(StatsAnswer):
    """The answer of `stats.installs`."""

    data: Installs


class HoursStats(StatsAnswer):
    """The answer of `stats.hours`."""

    data: Hours


class OnlineStats(StatsAnswer):
    """The answer of `stats.online`."""

    data: Online


class MonitorDay(TypedDict):
    """The checks of one day."""

    day: str
    checks: int
    ok: int
    down_secs: int


class Monitor(TypedDict):
    """An address that is checked."""

    id: str
    name: str
    url: str
    method: HttpMethod
    interval_secs: Interval
    timeout_ms: int
    expect_status: str  # `2xx`, `2xx-3xx` or an exact code.
    keyword: str | None
    paused: bool
    state: MonitorState
    state_since: int | None  # Unix epoch milliseconds.
    last_checked_at: int | None  # Unix epoch milliseconds.
    last_status: int | None
    last_ms: int | None
    last_error: FailureCause | None
    on_status_page: bool
    alert_sms: bool
    alert_webhook_url: str | None
    uptime_24h: float | None  # Percent; None without checks.
    uptime_30d: float | None
    uptime_90d: float | None
    days: list[MonitorDay]  # The last 90 days, oldest first.


class MonitorDetail(Monitor):
    """One monitor with more about it."""

    avg_ms: int | None  # Average of the last 24 hours.
    alert_webhook_secret: NotRequired[str | None]  # Only for keys with the `monitors` scope.


class Point(TypedDict):
    """The checks of one bucket of time."""

    t: int  # Unix epoch milliseconds.
    ms: int | None
    ok: int
    checks: int


class Checks(TypedDict):
    """Answer times and results over time."""

    range: ChecksRange
    avg_ms: int | None
    data: list[Point]


class Incident(TypedDict):
    """One outage."""

    id: int
    started_at: int  # Unix epoch milliseconds.
    ended_at: int | None
    cause: FailureCause
    status: int | None


class AlertMonitor(TypedDict):
    """The monitor of an alert."""

    id: str
    name: str
    url: str
    method: HttpMethod
    state: MonitorState
    last_status: int | None
    last_ms: int | None
    last_error: FailureCause | None


class MonitorAlert(TypedDict):
    """What a monitor webhook is about."""

    monitor: AlertMonitor
    incident: Incident


class MonitorDownEvent(TypedDict):
    """A monitor went down."""

    event: Literal["monitor.down"]
    created_at: int  # Unix epoch milliseconds.
    data: MonitorAlert


class MonitorUpEvent(TypedDict):
    """A monitor is up again."""

    event: Literal["monitor.up"]
    created_at: int  # Unix epoch milliseconds.
    data: MonitorAlert


WebhookEvent: TypeAlias = MonitorDownEvent | MonitorUpEvent
"""What a monitor sends to your `alert_webhook_url`. Look at `event["event"]`."""
