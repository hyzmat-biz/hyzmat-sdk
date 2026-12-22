use std::time::Duration;

use hyzmat_core::{HyzmatError, WebhookHeaders};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{CheckError, Incident, MonitorMethod, MonitorState};

/// The monitor an alert is about.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AlertMonitor {
    /// Monitor id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Checked address.
    pub url: String,
    /// Request method.
    pub method: MonitorMethod,
    /// How it is doing.
    pub state: MonitorState,
    /// HTTP status of the last check.
    pub last_status: Option<i64>,
    /// Answer time of the last check.
    pub last_ms: Option<i64>,
    /// Why the last check failed.
    pub last_error: Option<CheckError>,
}

/// The data of `monitor.down` and `monitor.up`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MonitorAlert {
    /// The monitor.
    pub monitor: AlertMonitor,
    /// The incident.
    pub incident: Incident,
}

/// An event of a webhook. `created_at` is epoch milliseconds.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[allow(clippy::large_enum_variant, missing_docs)]
pub enum WebhookEvent {
    /// `monitor.down`
    MonitorDown { created_at: i64, data: MonitorAlert },
    /// `monitor.up`
    MonitorUp { created_at: i64, data: MonitorAlert },
    /// An event, or a shape of its data, that this version of the SDK does not know.
    Unknown {
        event: String,
        created_at: Option<i64>,
        data: Value,
    },
}

#[derive(Deserialize)]
struct Envelope {
    event: String,
    #[serde(default)]
    created_at: Value,
    #[serde(default)]
    data: Value,
}

impl WebhookEvent {
    /// The event name, for example `monitor.down`.
    pub fn event(&self) -> &str {
        match self {
            Self::MonitorDown { .. } => "monitor.down",
            Self::MonitorUp { .. } => "monitor.up",
            Self::Unknown { event, .. } => event,
        }
    }

    fn read(envelope: Envelope) -> Self {
        let Envelope {
            event,
            created_at,
            data,
        } = envelope;
        let created_at = created_at.as_i64();
        let known = created_at.and_then(|created_at| {
            let alert = || MonitorAlert::deserialize(&data).ok();
            Some(match event.as_str() {
                "monitor.down" => Self::MonitorDown {
                    created_at,
                    data: alert()?,
                },
                "monitor.up" => Self::MonitorUp {
                    created_at,
                    data: alert()?,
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
/// Pass the body exactly as it arrived (not parsed JSON), the request headers, the monitor's
/// `alert_webhook_secret` and how old it may be, usually
/// [`DEFAULT_TOLERANCE`](crate::DEFAULT_TOLERANCE). Fails with code `invalid_signature`.
pub fn verify_webhook<H: WebhookHeaders + ?Sized>(
    raw_body: impl AsRef<[u8]>,
    headers: &H,
    secret: &str,
    tolerance: Duration,
) -> Result<WebhookEvent, HyzmatError> {
    let body = raw_body.as_ref();
    hyzmat_core::verify_webhook(body, headers, secret, tolerance)?;
    serde_json::from_slice(body)
        .map(WebhookEvent::read)
        .map_err(|error| {
            HyzmatError::new(
                0,
                "invalid_payload",
                "The webhook body is not a Hyzmat event.",
            )
            .with_source(error)
        })
}
