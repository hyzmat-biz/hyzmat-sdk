use std::time::Duration;

use hyzmat_core::{HyzmatError, WebhookEnvelope, WebhookHeaders, webhook_envelope};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Message;

/// The data of `device.online` and `device.offline`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeviceStatus {
    /// Device id.
    pub device_id: i64,
    /// Name of the phone.
    pub name: String,
    /// When the phone was last seen.
    pub at: Option<String>,
}

/// The data of `webhook.test`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TestData {
    /// A test text.
    pub message: String,
}

/// An event of a webhook. `created_at` is an RFC 3339 time.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[allow(clippy::large_enum_variant, missing_docs)]
pub enum WebhookEvent {
    /// `message.sent`
    MessageSent { created_at: String, data: Message },
    /// `message.delivered`
    MessageDelivered { created_at: String, data: Message },
    /// `message.failed`
    MessageFailed { created_at: String, data: Message },
    /// `message.expired`
    MessageExpired { created_at: String, data: Message },
    /// `message.received`
    MessageReceived { created_at: String, data: Message },
    /// `device.online`
    DeviceOnline {
        created_at: String,
        data: DeviceStatus,
    },
    /// `device.offline`
    DeviceOffline {
        created_at: String,
        data: DeviceStatus,
    },
    /// `webhook.test`
    Test { created_at: String, data: TestData },
    /// An event, or a shape of its data, that this version of the SDK does not know.
    Unknown {
        event: String,
        created_at: Option<String>,
        data: Value,
    },
}

impl WebhookEvent {
    /// The event name, for example `message.received`.
    pub fn event(&self) -> &str {
        match self {
            Self::MessageSent { .. } => "message.sent",
            Self::MessageDelivered { .. } => "message.delivered",
            Self::MessageFailed { .. } => "message.failed",
            Self::MessageExpired { .. } => "message.expired",
            Self::MessageReceived { .. } => "message.received",
            Self::DeviceOnline { .. } => "device.online",
            Self::DeviceOffline { .. } => "device.offline",
            Self::Test { .. } => "webhook.test",
            Self::Unknown { event, .. } => event,
        }
    }

    fn read(envelope: WebhookEnvelope) -> Self {
        fn typed<T: DeserializeOwned>(data: &Value) -> Option<T> {
            T::deserialize(data).ok()
        }
        let WebhookEnvelope {
            event,
            created_at,
            data,
            ..
        } = envelope;
        let known = created_at.clone().and_then(|created_at| {
            Some(match event.as_str() {
                "message.sent" => Self::MessageSent {
                    created_at,
                    data: typed(&data)?,
                },
                "message.delivered" => Self::MessageDelivered {
                    created_at,
                    data: typed(&data)?,
                },
                "message.failed" => Self::MessageFailed {
                    created_at,
                    data: typed(&data)?,
                },
                "message.expired" => Self::MessageExpired {
                    created_at,
                    data: typed(&data)?,
                },
                "message.received" => Self::MessageReceived {
                    created_at,
                    data: typed(&data)?,
                },
                "device.online" => Self::DeviceOnline {
                    created_at,
                    data: typed(&data)?,
                },
                "device.offline" => Self::DeviceOffline {
                    created_at,
                    data: typed(&data)?,
                },
                "webhook.test" => Self::Test {
                    created_at,
                    data: typed(&data)?,
                },
                _ => return None,
            })
        });
        known.unwrap_or(Self::Unknown {
            event,
            created_at,
            data,
        })
    }
}

/// Checks that a webhook really comes from Hyzmat and returns its event.
///
/// Pass the body exactly as it arrived (not parsed JSON), the request headers, the webhook secret and
/// how old it may be, usually [`DEFAULT_TOLERANCE`](crate::DEFAULT_TOLERANCE).
/// Fails with code `invalid_signature`.
pub fn verify_webhook<H: WebhookHeaders + ?Sized>(
    raw_body: impl AsRef<[u8]>,
    headers: &H,
    secret: &str,
    tolerance: Duration,
) -> Result<WebhookEvent, HyzmatError> {
    let body = raw_body.as_ref();
    hyzmat_core::verify_webhook(body, headers, secret, tolerance)?;
    webhook_envelope(body).map(WebhookEvent::read)
}
