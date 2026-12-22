"""What the SMS API answers. Every type is a plain `dict` at run time."""

from typing import Any, Literal, TypeAlias

from typing_extensions import NotRequired, TypedDict

MessageStatus: TypeAlias = Literal[
    "queued", "dispatched", "sent", "delivered", "failed", "expired", "received"
]
Direction: TypeAlias = Literal["out", "in"]
SendRoute: TypeAlias = Literal["auto", "pool", "own"]
InboundMode: TypeAlias = Literal["all", "replies", "allowed", "off"]
DeviceState: TypeAlias = Literal["online", "stale", "offline"]
EventName: TypeAlias = Literal[
    "message.sent",
    "message.delivered",
    "message.failed",
    "message.expired",
    "message.received",
    "device.online",
    "device.offline",
]

Message = TypedDict(
    "Message",
    {
        "id": str,
        "project_id": int,
        "device_id": int | None,  # The phone that handled it, once dispatched.
        "direction": Direction,
        "to": str | None,
        "from": str | None,  # Sender of an incoming message.
        "body": str,
        "segments": int,
        "status": MessageStatus,
        "error": str | None,
        "created_at": str,
        "updated_at": str,
        "expires_at": str,
        "route": Literal["pool", "own"],
        "sim_slot": int | None,
        "sim_number": str | None,
        "sms_at": str | None,
    },
)
"""One SMS, sent or received. Read the sender with `message["from"]`."""


class MessagePage(TypedDict):
    """One page of messages."""

    messages: list[Message]
    next_before: str | None
    """Newest-first reading: send as `before` for the next page; None on the last page."""
    next_after: NotRequired[str]
    """Only when `after` was sent: send it as `after` next time."""


class Device(TypedDict):
    """A phone linked to the project."""

    id: int
    name: str
    model: str
    android_version: str
    app_version: str
    pool: bool
    """A phone of the managed pool."""
    online: bool
    state: DeviceState
    last_seen_at: str | None
    last_connected_at: str | None
    created_at: str
    projects: list[int]
    rate_per_min: int
    inflight_limit: int
    inflight: int
    sent_today: int
    battery: int | None
    health: dict[str, Any]
    sims: list[dict[str, Any]]
    inbound_mode: InboundMode
    inbound_allow: list[str]


class Webhook(TypedDict):
    """A webhook of the project."""

    id: int
    url: str
    events: list[EventName]
    """Empty means every message event."""
    active: bool
    created_at: str
    secret: NotRequired[str]
    """Signing secret `whsec_…`. Sent only when the webhook is created."""


class Delivery(TypedDict):
    """One attempt to reach a webhook."""

    id: int
    """The value of the `X-Hyzmat-Delivery` header."""
    event: str
    status: Literal["pending", "ok", "failed"]
    attempts: int
    last_status: int | None
    last_error: str | None
    created_at: str
    delivered_at: str | None


class Queue(TypedDict):
    """How many messages are waiting, and how fast the phones can clear them."""

    queued: int
    inflight: int
    oldest_queued_seconds: int | None
    online_devices: int
    capacity_per_min: int
    estimated_drain_seconds: int | None
    devices: list[Device]


class DayStats(TypedDict):
    """Counts of one UTC day."""

    day: str
    sent: int
    failed: int
    received: int


class Stats(TypedDict):
    """Messages per day, with totals."""

    days: list[DayStats]
    sent: int
    failed: int
    received: int


class MessageEvent(TypedDict):
    """A message was sent, delivered, received, failed or expired."""

    event: Literal[
        "message.sent",
        "message.delivered",
        "message.failed",
        "message.expired",
        "message.received",
    ]
    created_at: str
    data: Message


class DeviceEventData(TypedDict):
    """The phone of a device event."""

    device_id: int
    name: str
    at: str | None
    """When the phone was last seen."""


class DeviceEvent(TypedDict):
    """A phone connected or went offline."""

    event: Literal["device.online", "device.offline"]
    created_at: str
    data: DeviceEventData


class TestEventData(TypedDict):
    """The text of a test delivery."""

    message: str


class TestEvent(TypedDict):
    """The delivery of `webhooks.test`."""

    event: Literal["webhook.test"]
    created_at: str
    data: TestEventData


WebhookEvent: TypeAlias = MessageEvent | DeviceEvent | TestEvent
"""What Hyzmat posts to your webhook. Branch on `event["event"]`."""
