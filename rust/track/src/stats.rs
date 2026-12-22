use hyzmat_core::{Call, HyzmatError};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::{HyzmatTrack, Platform};

hyzmat_core::string_enum! {
    /// A period.
    pub enum RangePreset {
        Today = "today",
        Yesterday = "yesterday",
        Last24Hours = "24h",
        Last7Days = "7d",
        Last30Days = "30d",
        Last90Days = "90d",
        ThisMonth = "this_month",
        LastMonth = "last_month",
        Last12Months = "12m",
        Custom = "custom",
    }
}

hyzmat_core::string_enum! {
    /// The step of a series.
    pub enum Bucket {
        Hour = "hour",
        Day = "day",
        Month = "month",
    }
}

hyzmat_core::string_enum! {
    /// What a breakdown groups by.
    pub enum Dimension {
        Page = "page",
        Entry = "entry",
        Exit = "exit",
        Referrer = "referrer",
        Channel = "channel",
        UtmSource = "utm_source",
        UtmMedium = "utm_medium",
        UtmCampaign = "utm_campaign",
        Country = "country",
        Region = "region",
        City = "city",
        Browser = "browser",
        Os = "os",
        Device = "device",
        Screen = "screen",
        AppVersion = "app_version",
        Event = "event",
        Platform = "platform",
        Store = "store",
    }
}

hyzmat_core::string_enum! {
    /// What a breakdown counts instead of views.
    pub enum CountBy {
        Visits = "visits",
    }
}

hyzmat_core::params! {
    /// The period of the numbers.
    pub struct PeriodParams {
        into {
            /// First day `YYYY-MM-DD`, with [`RangePreset::Custom`].
            from: String,
            /// Last day `YYYY-MM-DD`, with [`RangePreset::Custom`].
            to: String,
        }
        optional {
            /// Period.
            range: RangePreset,
            /// Only this platform.
            platform: Platform,
        }
    }
}

/// Adds the period and the row filters to a `params!` struct.
macro_rules! filtered {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(required { $($required:tt)* })?
            into { $($into:tt)* }
            optional { $($optional:tt)* }
        }
    ) => {
        hyzmat_core::params! {
            $(#[$meta])*
            pub struct $name {
                $(required { $($required)* })?
                into {
                    $($into)*
                    /// First day `YYYY-MM-DD`, with [`RangePreset::Custom`].
                    from: String,
                    /// Last day `YYYY-MM-DD`, with [`RangePreset::Custom`].
                    to: String,
                    /// Only rows with this page.
                    page: String,
                    /// Only rows with this referrer.
                    referrer: String,
                    /// Only rows with this channel.
                    channel: String,
                    /// Only rows with this UTM source.
                    utm_source: String,
                    /// Only rows with this UTM medium.
                    utm_medium: String,
                    /// Only rows with this UTM campaign.
                    utm_campaign: String,
                    /// Only rows with this country.
                    country: String,
                    /// Only rows with this region.
                    region: String,
                    /// Only rows with this city.
                    city: String,
                    /// Only rows with this browser.
                    browser: String,
                    /// Only rows with this system.
                    os: String,
                    /// Only rows with this device.
                    device: String,
                    /// Only rows with this screen.
                    screen: String,
                    /// Only rows with this app version.
                    app_version: String,
                }
                optional {
                    $($optional)*
                    /// Period.
                    range: RangePreset,
                    /// Only this platform.
                    platform: Platform,
                }
            }
        }
    };
}

filtered! {
    /// The period and which rows count.
    pub struct StatsParams {
        into {
            /// Only rows with this event.
            event: String,
        }
        optional {}
    }
}

filtered! {
    /// What to group by, the period and which rows count.
    pub struct BreakdownParams {
        required {
            /// What to group by.
            dim: Dimension,
        }
        into {
            /// Only rows with this event.
            event: String,
        }
        optional {
            /// Count visits instead of views.
            count: CountBy,
        }
    }
}

filtered! {
    /// Which event, and with `prop` which of its properties.
    pub struct PropsParams {
        required {
            /// Event name.
            event: String,
        }
        into {
            /// Property key: the answer then holds its values.
            prop: String,
        }
        optional {}
    }
}

/// The period an answer covers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StatsRange {
    /// Period.
    pub preset: RangePreset,
    /// Start.
    pub from: String,
    /// End.
    pub to: String,
    /// Step of the series.
    pub bucket: Bucket,
    /// Time zone of the days.
    pub timezone: String,
}

/// Every answer of `stats` has the period it covers next to its data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Stats<T> {
    /// The period.
    pub range: StatsRange,
    /// `false` when the site counts visitors without a lasting id: then a visitor of two days counts
    /// twice.
    pub persistent_ids: bool,
    /// The numbers.
    pub data: T,
}

/// Totals of a period.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Summary {
    /// Visitors.
    pub visitors: i64,
    /// Visits.
    pub visits: i64,
    /// Page views.
    pub pageviews: i64,
    /// Bounce rate.
    pub bounce_rate: Option<f64>,
    /// Seconds.
    pub duration: Option<f64>,
}

/// Totals of one step of a series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SeriesPoint {
    /// Time of the step.
    pub t: String,
    /// Visitors.
    pub visitors: i64,
    /// Visits.
    pub visits: i64,
    /// Page views.
    pub pageviews: i64,
    /// Bounce rate.
    pub bounce_rate: Option<f64>,
    /// Seconds.
    pub duration: Option<f64>,
}

/// Visitors, visits and page views, with the period before to compare.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Overview {
    /// This period.
    pub current: Summary,
    /// The period before.
    pub previous: Summary,
    /// This period step by step.
    pub series: Vec<SeriesPoint>,
    /// The period before step by step.
    pub previous_series: Vec<SeriesPoint>,
    /// Whether the site sends events.
    pub has_events: bool,
}

/// One day of activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ActiveDay {
    /// Day.
    pub day: String,
    /// Visitors.
    pub visitors: i64,
    /// New visitors.
    pub new_visitors: i64,
    /// Sessions.
    pub sessions: i64,
    /// Time spent.
    pub engaged_seconds: Option<f64>,
}

/// Active people per day, week and month.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Active {
    /// The day of `dau`, `wau` and `mau`.
    pub day: String,
    /// Daily active.
    pub dau: i64,
    /// Weekly active.
    pub wau: i64,
    /// Monthly active.
    pub mau: i64,
    /// Signed in.
    pub signed_in: i64,
    /// New visitors.
    pub new_visitors: i64,
    /// Day by day.
    pub days: Vec<ActiveDay>,
}

/// The numbers of one value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ValueRow {
    /// The value.
    pub value: String,
    /// Visitors.
    pub visitors: i64,
    /// Views or visits.
    pub count: i64,
}

/// The top values of one dimension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Breakdown {
    /// The dimension.
    pub dim: String,
    /// Top values.
    pub rows: Vec<ValueRow>,
}

/// A property of an event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PropKey {
    /// Property key.
    pub key: String,
    /// How often it was sent.
    pub count: i64,
}

/// The properties of an event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PropKeys {
    /// Event name.
    pub event: String,
    /// Its properties.
    pub keys: Vec<PropKey>,
}

/// The values of one property.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PropValues {
    /// Event name.
    pub event: String,
    /// Property key.
    pub prop: String,
    /// Top values.
    pub rows: Vec<ValueRow>,
}

/// The answer of [`Statistics::props`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PropStats {
    /// When `prop` was given.
    Values(PropValues),
    /// Without `prop`.
    Keys(PropKeys),
}

/// The visitors who came first in one week.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Cohort {
    /// The week.
    pub week: String,
    /// Visitors.
    pub visitors: i64,
    /// Back after 1 day.
    pub d1: Option<i64>,
    /// Back after 7 days.
    pub d7: Option<i64>,
    /// Back after 30 days.
    pub d30: Option<i64>,
}

/// How many people come back after 1, 7 and 30 days.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Retention {
    /// Week by week.
    pub cohorts: Vec<Cohort>,
    /// After 1 day.
    pub d1: Option<f64>,
    /// After 7 days.
    pub d7: Option<f64>,
    /// After 30 days.
    pub d30: Option<f64>,
}

/// Visitors per version on one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VersionDay {
    /// Day.
    pub day: String,
    /// In the order of [`Versions::top`].
    pub counts: Vec<i64>,
}

/// The share of one version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VersionShare {
    /// Platform.
    pub platform: String,
    /// Version.
    pub version: String,
    /// Visitors.
    pub visitors: i64,
    /// Share of visitors.
    pub share: f64,
}

/// Which app versions people use.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Versions {
    /// The most used versions.
    pub top: Vec<String>,
    /// Day by day.
    pub days: Vec<VersionDay>,
    /// Now.
    pub current: Vec<VersionShare>,
}

/// A release and how many use it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ReleaseReportRow {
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
    /// Visitors.
    pub visitors: i64,
    /// Share of visitors.
    pub share: f64,
}

/// The releases of a period.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReleaseReport {
    /// Releases.
    pub releases: Vec<ReleaseReportRow>,
}

/// Installs of one step of a series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InstallPoint {
    /// Time of the step.
    pub t: String,
    /// New installs.
    pub installs: i64,
    /// Upgrades.
    pub upgrades: i64,
    /// Downloads.
    pub downloads: i64,
}

/// Installs from one store.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StoreInstalls {
    /// Store.
    pub store: String,
    /// New installs.
    pub installs: i64,
    /// Upgrades.
    pub upgrades: i64,
    /// Downloads.
    pub downloads: i64,
}

/// Installs, upgrades and downloads of your app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Installs {
    /// New installs.
    pub installs: i64,
    /// Upgrades.
    pub upgrades: i64,
    /// Downloads.
    pub downloads: i64,
    /// Step by step.
    pub series: Vec<InstallPoint>,
    /// By store.
    pub stores: Vec<StoreInstalls>,
}

/// Visitors by day of the week and hour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Hours {
    /// Visits by weekday (Monday first) and start hour.
    pub grid: Vec<Vec<i64>>,
}

/// Who is on the site right now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Online {
    /// Everyone.
    pub total: i64,
    /// On the web.
    pub web: i64,
    /// In the iOS app.
    pub ios: i64,
    /// In the Android app.
    pub android: i64,
    /// Signed in.
    pub signed_in: i64,
    /// Live connections.
    pub live: i64,
}

impl HyzmatTrack {
    /// Statistics.
    pub fn stats(&self) -> Statistics<'_> {
        Statistics { track: self }
    }
}

/// Statistics.
#[derive(Debug, Clone, Copy)]
pub struct Statistics<'a> {
    track: &'a HyzmatTrack,
}

impl Statistics<'_> {
    async fn read<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &impl Serialize,
    ) -> Result<Stats<T>, HyzmatError> {
        let call = Call::get(path).query(params)?;
        self.track.core.json(call).await
    }

    /// Visitors, visits and page views, with the period before to compare.
    pub async fn overview(&self, params: StatsParams) -> Result<Stats<Overview>, HyzmatError> {
        self.read("/stats/overview", &params).await
    }

    /// Active people per day, week and month.
    pub async fn active(&self, params: PeriodParams) -> Result<Stats<Active>, HyzmatError> {
        self.read("/stats/active", &params).await
    }

    /// The top values of one dimension, for example pages or countries.
    pub async fn breakdown(
        &self,
        params: BreakdownParams,
    ) -> Result<Stats<Breakdown>, HyzmatError> {
        self.read("/stats/breakdown", &params).await
    }

    /// The properties of an event; with `prop`, the values of that property.
    pub async fn props(&self, params: PropsParams) -> Result<Stats<PropStats>, HyzmatError> {
        self.read("/stats/props", &params).await
    }

    /// How many people come back after 1, 7 and 30 days.
    pub async fn retention(&self, params: PeriodParams) -> Result<Stats<Retention>, HyzmatError> {
        self.read("/stats/retention", &params).await
    }

    /// Which app versions people use.
    pub async fn versions(&self, params: PeriodParams) -> Result<Stats<Versions>, HyzmatError> {
        self.read("/stats/versions", &params).await
    }

    /// The releases of a period and how many use them.
    pub async fn releases(
        &self,
        params: PeriodParams,
    ) -> Result<Stats<ReleaseReport>, HyzmatError> {
        self.read("/stats/releases", &params).await
    }

    /// Installs, upgrades and downloads.
    pub async fn installs(&self, params: PeriodParams) -> Result<Stats<Installs>, HyzmatError> {
        self.read("/stats/installs", &params).await
    }

    /// Visitors by day of the week and hour.
    pub async fn hours(&self, params: StatsParams) -> Result<Stats<Hours>, HyzmatError> {
        self.read("/stats/hours", &params).await
    }

    /// Who is on the site right now.
    pub async fn online(&self) -> Result<Stats<Online>, HyzmatError> {
        self.track.core.json(Call::get("/stats/online")).await
    }
}
