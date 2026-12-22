use std::collections::BTreeMap;

use hyzmat_core::{Call, HyzmatError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::HyzmatTrack;

hyzmat_core::string_enum! {
    /// Where something happened.
    pub enum Platform {
        Web = "web",
        Ios = "ios",
        Android = "android",
    }
}

hyzmat_core::params! {
    /// Something that happened, reported by your backend. `cid` needs `platform`.
    pub struct ServerEvent {
        required {
            /// Event name.
            name: String,
        }
        into {
            /// Page address.
            url: String,
            /// Screen of an app.
            screen: String,
            /// Where the visitor came from.
            referrer: String,
            /// Your stable id for this visitor or install.
            cid: String,
            /// App version.
            app_version: String,
            /// Build number.
            build: String,
            /// Store the app came from.
            store: String,
            /// Language.
            lang: String,
            /// Version of the system.
            os_version: String,
            /// Device model.
            device: String,
            /// Width x height, such as `390x844`.
            screen_size: String,
            /// Time zone.
            tz: String,
            /// Id of the running over-the-air update.
            ota_id: String,
            /// The visitor's address, for the place; never stored.
            ip: String,
            /// The visitor's user agent.
            user_agent: String,
        }
        optional {
            /// Epoch milliseconds; counted only within the last 24 hours.
            ts: i64,
            /// Platform.
            platform: Platform,
            /// Texts, numbers and booleans. Keys up to 32 characters; texts are cut at 128.
            props: BTreeMap<String, Value>,
            /// Whether the visitor is signed in.
            signed_in: bool,
        }
    }
}

impl ServerEvent {
    /// Adds one property: a text, a number or a boolean.
    pub fn prop(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.props
            .get_or_insert_default()
            .insert(key.into(), value.into());
        self
    }
}

/// What [`Events::send`] takes: one event or a list of up to 50.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EventBatch {
    events: Vec<ServerEvent>,
}

impl From<ServerEvent> for EventBatch {
    fn from(event: ServerEvent) -> Self {
        Self {
            events: vec![event],
        }
    }
}

impl From<Vec<ServerEvent>> for EventBatch {
    fn from(events: Vec<ServerEvent>) -> Self {
        Self { events }
    }
}

impl<const N: usize> From<[ServerEvent; N]> for EventBatch {
    fn from(events: [ServerEvent; N]) -> Self {
        Self {
            events: events.into(),
        }
    }
}

/// How many events were taken.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Accepted {
    /// Number of events.
    pub accepted: i64,
}

hyzmat_core::params! {
    /// A release of your app.
    pub struct NewRelease {
        required {
            /// `ios` or `android`.
            platform: Platform,
            /// Version.
            version: String,
        }
        into {
            /// Build number.
            build: String,
            /// RFC 3339 time.
            released_at: String,
            /// What is new.
            notes: String,
        }
    }
}

/// A release on the charts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Release {
    /// Release id.
    pub id: i64,
    /// Platform.
    pub platform: Platform,
    /// Version.
    pub version: String,
    /// Build number.
    pub build: String,
    /// How it was reported.
    pub source: String,
    /// RFC 3339 time it was first seen.
    pub first_seen_at: Option<String>,
    /// RFC 3339 time of the release.
    pub released_at: Option<String>,
    /// What is new.
    pub notes: Option<String>,
}

impl HyzmatTrack {
    /// Events from your backend.
    pub fn events(&self) -> Events<'_> {
        Events { track: self }
    }

    /// Releases of your app.
    pub fn releases(&self) -> Releases<'_> {
        Releases { track: self }
    }
}

/// Events from your backend.
#[derive(Debug, Clone, Copy)]
pub struct Events<'a> {
    track: &'a HyzmatTrack,
}

impl Events<'_> {
    /// Sends one event or up to 50 at once. One invalid event refuses them all.
    pub async fn send(&self, events: impl Into<EventBatch>) -> Result<Accepted, HyzmatError> {
        let call = Call::post("/events").json(&events.into())?;
        self.track.core.json(call).await
    }
}

/// Releases of your app.
#[derive(Debug, Clone, Copy)]
pub struct Releases<'a> {
    track: &'a HyzmatTrack,
}

impl Releases<'_> {
    /// Marks a release on the charts. The same version again changes the first one.
    pub async fn create(&self, release: NewRelease) -> Result<Release, HyzmatError> {
        let call = Call::post("/releases").json(&release)?;
        self.track.core.json(call).await
    }
}
