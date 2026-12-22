use hyzmat_core::{Call, HyzmatError, segment};
use serde::{Deserialize, Serialize};

use crate::{HyzmatTrack, RangePreset};

hyzmat_core::string_enum! {
    /// How a monitor asks.
    pub enum MonitorMethod {
        Get = "GET",
        Head = "HEAD",
    }
}

hyzmat_core::string_enum! {
    /// How the address is doing.
    pub enum MonitorState {
        Pending = "pending",
        Up = "up",
        Down = "down",
        Paused = "paused",
    }
}

hyzmat_core::string_enum! {
    /// Why a check failed.
    pub enum CheckError {
        Dns = "dns",
        Connect = "connect",
        Tls = "tls",
        Timeout = "timeout",
        Status = "status",
        Keyword = "keyword",
        Blocked = "blocked",
    }
}

/// The checks of one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MonitorDay {
    /// Day.
    pub day: String,
    /// Checks made.
    pub checks: i64,
    /// Checks that passed.
    pub ok: i64,
    /// Seconds down.
    pub down_secs: i64,
}

/// An address that is checked again and again. Times are epoch milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Monitor {
    /// Monitor id.
    pub id: String,
    /// Name.
    pub name: String,
    /// Checked address.
    pub url: String,
    /// Request method.
    pub method: MonitorMethod,
    /// Seconds between checks.
    pub interval_secs: i64,
    /// Time limit of a check.
    pub timeout_ms: i64,
    /// `2xx`, `2xx-3xx` or an exact code.
    pub expect_status: String,
    /// Text the page must contain.
    pub keyword: Option<String>,
    /// Not checked for now.
    pub paused: bool,
    /// How it is doing.
    pub state: MonitorState,
    /// Since when.
    pub state_since: Option<i64>,
    /// Last check.
    pub last_checked_at: Option<i64>,
    /// HTTP status of the last check.
    pub last_status: Option<i64>,
    /// Answer time of the last check.
    pub last_ms: Option<i64>,
    /// Why the last check failed.
    pub last_error: Option<CheckError>,
    /// Shown on the status page.
    pub on_status_page: bool,
    /// Sends an SMS when it goes down.
    pub alert_sms: bool,
    /// Webhook called when it goes down or comes up.
    pub alert_webhook_url: Option<String>,
    /// Percent up; `None` without checks.
    pub uptime_24h: Option<f64>,
    /// Percent up; `None` without checks.
    pub uptime_30d: Option<f64>,
    /// Percent up; `None` without checks.
    pub uptime_90d: Option<f64>,
    /// The last 90 days, oldest first.
    pub days: Vec<MonitorDay>,
}

/// One monitor with its details.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MonitorDetail {
    /// The monitor.
    #[serde(flatten)]
    pub monitor: Monitor,
    /// Average answer time of the last 24 hours.
    pub avg_ms: Option<i64>,
    /// The secret for [`verify_webhook`](crate::verify_webhook); only for keys with the `monitors`
    /// scope.
    pub alert_webhook_secret: Option<String>,
}

hyzmat_core::params! {
    /// A new monitor.
    pub struct NewMonitor {
        required {
            /// Name.
            name: String,
            /// `http` or `https`; ports 80, 443 and 8000-8999; public addresses only.
            url: String,
        }
        into {
            /// Text the page must contain; `GET` only.
            keyword: String,
            /// `2xx`, `2xx-3xx` or an exact code.
            expect_status: String,
            /// Webhook called when it goes down or comes up.
            alert_webhook_url: String,
        }
        optional {
            /// Request method.
            method: MonitorMethod,
            /// 60, 300, 900 or 3600. The plan sets the shortest one.
            interval_secs: u32,
            /// Time limit of a check.
            timeout_ms: u32,
            /// Create it paused.
            paused: bool,
            /// Show it on the status page.
            on_status_page: bool,
            /// Send an SMS when it goes down.
            alert_sms: bool,
        }
    }
}

hyzmat_core::params! {
    /// Changes of a monitor. Only what you set changes.
    ///
    /// `keyword` and `alert_webhook_url` have three states: not set keeps them,
    /// `.keyword(Some(text))` changes them, `.keyword(None)` removes them (sends `null`).
    pub struct MonitorChanges {
        into {
            /// Name.
            name: String,
            /// Checked address.
            url: String,
            /// `2xx`, `2xx-3xx` or an exact code.
            expect_status: String,
        }
        optional {
            /// Text the page must contain; `None` removes it.
            keyword: Option<String>,
            /// Webhook address; `None` removes it.
            alert_webhook_url: Option<String>,
            /// Request method.
            method: MonitorMethod,
            /// 60, 300, 900 or 3600. The plan sets the shortest one.
            interval_secs: u32,
            /// Time limit of a check.
            timeout_ms: u32,
            /// Pause or go on.
            paused: bool,
            /// Show it on the status page.
            on_status_page: bool,
            /// Send an SMS when it goes down.
            alert_sms: bool,
        }
    }
}

hyzmat_core::params! {
    /// How many monitors.
    pub struct ListMonitors {
        optional {
            /// How many to return.
            limit: u32,
        }
    }
}

hyzmat_core::params! {
    /// Which checks.
    pub struct ChecksParams {
        optional {
            /// 24 hours, 7, 30 or 90 days.
            range: RangePreset,
        }
    }
}

/// Checks of one step of time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CheckPoint {
    /// Epoch milliseconds.
    pub t: i64,
    /// Answer time.
    pub ms: Option<i64>,
    /// Checks that passed.
    pub ok: i64,
    /// Checks made.
    pub checks: i64,
}

/// Answer times and results over time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Checks {
    /// Period.
    pub range: RangePreset,
    /// Average answer time.
    pub avg_ms: Option<i64>,
    /// Step by step.
    pub data: Vec<CheckPoint>,
}

hyzmat_core::params! {
    /// How many incidents.
    pub struct ListIncidents {
        optional {
            /// How many to return.
            limit: u32,
        }
    }
}

/// A time the address was down. Times are epoch milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Incident {
    /// Incident id.
    pub id: i64,
    /// Start.
    pub started_at: i64,
    /// End; `None` while it lasts.
    pub ended_at: Option<i64>,
    /// Why.
    pub cause: CheckError,
    /// HTTP status.
    pub status: Option<i64>,
}

#[derive(Deserialize)]
struct List<T> {
    data: Vec<T>,
}

impl HyzmatTrack {
    /// Website monitors.
    pub fn monitors(&self) -> Monitors<'_> {
        Monitors { track: self }
    }
}

/// Website monitors.
#[derive(Debug, Clone, Copy)]
pub struct Monitors<'a> {
    track: &'a HyzmatTrack,
}

impl Monitors<'_> {
    /// List monitors.
    pub async fn list(&self, params: ListMonitors) -> Result<Vec<Monitor>, HyzmatError> {
        let call = Call::get("/monitors").query(&params)?;
        let list: List<Monitor> = self.track.core.json(call).await?;
        Ok(list.data)
    }

    /// Starts to check an address. With `alert_webhook_url`, the answer holds the
    /// `alert_webhook_secret`.
    pub async fn create(&self, monitor: NewMonitor) -> Result<MonitorDetail, HyzmatError> {
        let call = Call::post("/monitors").json(&monitor)?;
        self.track.core.json(call).await
    }

    /// Get a monitor.
    pub async fn get(&self, id: &str) -> Result<MonitorDetail, HyzmatError> {
        let path = format!("/monitors/{}", segment(id));
        self.track.core.json(Call::get(path)).await
    }

    /// Change a monitor.
    pub async fn update(
        &self,
        id: &str,
        changes: MonitorChanges,
    ) -> Result<MonitorDetail, HyzmatError> {
        let path = format!("/monitors/{}", segment(id));
        self.track
            .core
            .json(Call::patch(path).json(&changes)?)
            .await
    }

    /// Delete a monitor.
    pub async fn delete(&self, id: &str) -> Result<(), HyzmatError> {
        let path = format!("/monitors/{}", segment(id));
        self.track.core.empty(Call::delete(path)).await
    }

    /// Answer times and results over time.
    pub async fn checks(&self, id: &str, params: ChecksParams) -> Result<Checks, HyzmatError> {
        let path = format!("/monitors/{}/checks", segment(id));
        self.track.core.json(Call::get(path).query(&params)?).await
    }

    /// When the address was down and why, newest first.
    pub async fn incidents(
        &self,
        id: &str,
        params: ListIncidents,
    ) -> Result<Vec<Incident>, HyzmatError> {
        let path = format!("/monitors/{}/incidents", segment(id));
        let call = Call::get(path).query(&params)?;
        let list: List<Incident> = self.track.core.json(call).await?;
        Ok(list.data)
    }
}
