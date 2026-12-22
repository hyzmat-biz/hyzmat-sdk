use serde::{Deserialize, Serialize};
use serde_json::Value;

hyzmat_core::string_enum! {
    /// Whether a message goes out or came in.
    pub enum Direction {
        Out = "out",
        In = "in",
    }
}

hyzmat_core::string_enum! {
    /// Where a message is on its way.
    pub enum MessageStatus {
        Queued = "queued",
        Dispatched = "dispatched",
        Sent = "sent",
        Delivered = "delivered",
        Failed = "failed",
        Expired = "expired",
        Received = "received",
    }
}

hyzmat_core::string_enum! {
    /// Which phones send a message. `pool`: our managed phones. `own`: only the project's linked
    /// phones. `auto` (only when sending): let the gateway choose.
    pub enum Route {
        Auto = "auto",
        Pool = "pool",
        Own = "own",
    }
}

hyzmat_core::string_enum! {
    /// Which incoming texts a phone keeps.
    pub enum InboundMode {
        All = "all",
        Replies = "replies",
        Allowed = "allowed",
        Off = "off",
    }
}

hyzmat_core::string_enum! {
    /// Whether a phone is connected and answering.
    pub enum DeviceState {
        Online = "online",
        Stale = "stale",
        Offline = "offline",
    }
}

hyzmat_core::string_enum! {
    /// The events a webhook can get.
    pub enum EventName {
        MessageSent = "message.sent",
        MessageDelivered = "message.delivered",
        MessageFailed = "message.failed",
        MessageExpired = "message.expired",
        MessageReceived = "message.received",
        DeviceOnline = "device.online",
        DeviceOffline = "device.offline",
    }
}

hyzmat_core::string_enum! {
    /// Whether a webhook delivery arrived.
    pub enum DeliveryStatus {
        Pending = "pending",
        Ok = "ok",
        Failed = "failed",
    }
}

/// A sent or received SMS. Times are RFC 3339 strings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Message {
    /// Message id.
    pub id: String,
    /// The project.
    pub project_id: i64,
    /// Phone that handled the message, once dispatched.
    pub device_id: Option<i64>,
    /// Sent or received.
    pub direction: Direction,
    /// Recipient of an outgoing message. Incoming: the number of the SIM that received it.
    pub to: Option<String>,
    /// Sender of an incoming message (number or sender name).
    pub from: Option<String>,
    /// The text.
    pub body: String,
    /// Where the message is.
    pub status: MessageStatus,
    /// Which phones send it.
    pub route: Route,
    /// SMS parts: 160/153 characters (GSM-7) or 70/67 (Unicode).
    pub segments: i64,
    /// Why it failed.
    pub error: Option<String>,
    /// Incoming: SIM that received the text, 0-based.
    pub sim_slot: Option<i64>,
    /// Incoming: that SIM's number.
    pub sim_number: Option<String>,
    /// Incoming: the time the mobile network stamped on the text.
    pub sms_at: Option<String>,
    /// When a waiting message gives up.
    pub expires_at: String,
    /// When it was created.
    pub created_at: String,
    /// When it last changed.
    pub updated_at: String,
}

/// One page of messages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MessagePage {
    /// The messages.
    pub messages: Vec<Message>,
    /// Newest-first reading: send as `before` for the next page; `None` on the last page.
    pub next_before: Option<String>,
    /// Only when `after` was sent: send it as `after` next time.
    pub next_after: Option<String>,
}

/// A phone linked to the project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Device {
    /// Device id.
    pub id: i64,
    /// Name of the phone.
    pub name: String,
    /// Phone model.
    pub model: String,
    /// Android version.
    pub android_version: String,
    /// Version of the Hyzmat app.
    pub app_version: String,
    /// Battery percent, as last reported.
    pub battery: Option<i64>,
    /// Phone settings that keep it online, as the app last reported them.
    pub health: Value,
    /// SIM cards.
    pub sims: Vec<Value>,
    /// Which incoming texts the phone keeps.
    pub inbound_mode: InboundMode,
    /// Numbers allowed with `inbound_mode: allowed`.
    pub inbound_allow: Vec<String>,
    /// Messages the phone holds right now.
    pub inflight: i64,
    /// Most messages the phone may hold at once.
    pub inflight_limit: i64,
    /// Messages per minute the phone is asked to send.
    pub rate_per_min: i64,
    /// Messages handed to the phone since 00:00 UTC.
    pub sent_today: i64,
    /// A phone of the managed pool.
    pub pool: bool,
    /// Ids of the projects the phone is linked to.
    pub projects: Vec<i64>,
    /// True when `state` is `online` or `stale`.
    pub online: bool,
    /// Whether the phone is connected and answering.
    pub state: DeviceState,
    /// Last time the phone connected.
    pub last_connected_at: Option<String>,
    /// Last time the phone was heard from.
    pub last_seen_at: Option<String>,
    /// When it was linked.
    pub created_at: String,
}

/// The state of the send queue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Queue {
    /// Waiting for a phone.
    pub queued: i64,
    /// Handed to a phone, not finished yet.
    pub inflight: i64,
    /// Phones that are online.
    pub online_devices: i64,
    /// Messages per minute the online phones can send together.
    pub capacity_per_min: i64,
    /// Rough time to empty the queue; `None` when no phone is online.
    pub estimated_drain_seconds: Option<i64>,
    /// How long the oldest waiting message has waited.
    pub oldest_queued_seconds: Option<i64>,
    /// The phones.
    pub devices: Vec<Device>,
}

/// Messages of one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DayStats {
    /// The day, `YYYY-MM-DD`.
    pub day: String,
    /// Sent.
    pub sent: i64,
    /// Failed.
    pub failed: i64,
    /// Received.
    pub received: i64,
}

/// Messages per day, with totals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Stats {
    /// One entry per day.
    pub days: Vec<DayStats>,
    /// Sent in all these days.
    pub sent: i64,
    /// Failed in all these days.
    pub failed: i64,
    /// Received in all these days.
    pub received: i64,
}

/// A webhook of the project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Webhook {
    /// Webhook id.
    pub id: i64,
    /// Where events are sent.
    pub url: String,
    /// Empty means every message event. Device events must be listed.
    pub events: Vec<EventName>,
    /// Whether events are sent.
    pub active: bool,
    /// Signing secret `whsec_…`. Sent only when the webhook is created.
    pub secret: Option<String>,
    /// When it was created.
    pub created_at: String,
}

/// One attempt to deliver an event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Delivery {
    /// The value of the `X-Hyzmat-Delivery` header.
    pub id: i64,
    /// The event name.
    pub event: String,
    /// Whether it arrived.
    pub status: DeliveryStatus,
    /// Attempts so far.
    pub attempts: i64,
    /// HTTP status of the last attempt.
    pub last_status: Option<i64>,
    /// Error of the last attempt.
    pub last_error: Option<String>,
    /// When the event happened.
    pub created_at: String,
    /// When it arrived.
    pub delivered_at: Option<String>,
}

hyzmat_core::params! {
    /// An SMS to send.
    pub struct SendMessage {
        required {
            /// Phone number, with `+`.
            to: String,
            /// The text.
            body: String,
        }
        optional {
            /// Which phones send it.
            route: Route,
            /// Give up after this many seconds in the queue.
            ttl_seconds: u32,
        }
        local {
            /// Your own id for this send, up to 128 printable ASCII characters.
            /// The same key sends once.
            idempotency_key: String,
        }
    }
}

hyzmat_core::params! {
    /// Which messages to list.
    pub struct ListMessages {
        into {
            /// `next_before` from the previous page.
            before: String,
            /// Id of the last message you have; returns what came after it, oldest first.
            /// An empty string starts at the oldest.
            after: String,
            /// Only texts received from this number (with `+`) or sender name.
            from: String,
            /// Part of the phone number or of the text.
            q: String,
        }
        optional {
            /// Page size.
            limit: u32,
            /// Only this status.
            status: MessageStatus,
            /// `In`: received. `Out`: sent.
            direction: Direction,
        }
    }
}

hyzmat_core::params! {
    /// Which days to count.
    pub struct StatsParams {
        optional {
            /// Days to return, today included.
            days: u32,
        }
    }
}

hyzmat_core::params! {
    /// A webhook to add.
    pub struct CreateWebhook {
        required {
            /// Where events are sent.
            url: String,
        }
        optional {
            /// Empty means every message event. Device events must be listed.
            events: Vec<EventName>,
        }
    }
}

hyzmat_core::params! {
    /// Changes to a webhook. What you do not set stays as it is.
    pub struct UpdateWebhook {
        into {
            /// Where events are sent.
            url: String,
        }
        optional {
            /// The events to get.
            events: Vec<EventName>,
            /// Whether events are sent.
            active: bool,
        }
    }
}
