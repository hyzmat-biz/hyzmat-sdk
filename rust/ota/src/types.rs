use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

hyzmat_core::string_enum! {
    /// Phone platform.
    pub enum Platform {
        Ios = "ios",
        Android = "android",
    }
}

hyzmat_core::string_enum! {
    /// Where an app was installed from.
    pub enum Distribution {
        AppStore = "appstore",
        TestFlight = "testflight",
        Play = "play",
        Sideload = "sideload",
    }
}

hyzmat_core::string_enum! {
    /// What a token may do.
    pub enum Scope {
        Publish = "publish",
        Read = "read",
        Keys = "keys",
        Push = "push",
    }
}

hyzmat_core::string_enum! {
    /// What an update does.
    pub enum UpdateKind {
        Bundle = "bundle",
        Rollback = "rollback",
    }
}

hyzmat_core::string_enum! {
    /// Whether an update is served.
    pub enum UpdateStatus {
        Active = "active",
        Halted = "halted",
    }
}

hyzmat_core::string_enum! {
    /// Whether a push is shown to the user.
    pub enum PushKind {
        Visible = "visible",
        Silent = "silent",
    }
}

/// What a token is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TokenInfo {
    /// Name of the token.
    pub name: String,
    /// The app of the token; `None` for an account token.
    pub app: Option<String>,
    /// What it may do.
    pub scopes: Vec<Scope>,
}

hyzmat_core::params! {
    /// A file of an update, to see whether the server has it.
    #[serde(rename_all = "camelCase")]
    pub struct AssetToCheck {
        required {
            /// SHA-256 of the file, base64url without padding.
            hash: String,
        }
        optional {
            /// Size in bytes.
            size: i64,
        }
    }
}

impl From<&str> for AssetToCheck {
    fn from(hash: &str) -> Self {
        Self::new(hash)
    }
}

impl From<String> for AssetToCheck {
    fn from(hash: String) -> Self {
        Self::new(hash)
    }
}

/// The files the server does not have.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetCheckResult {
    /// Hashes to upload.
    pub missing: Vec<String>,
}

hyzmat_core::params! {
    /// How to store an uploaded file.
    pub struct AssetUpload {
        into {
            /// File extension with the dot.
            ext: String,
            /// Content type of the file.
            content_type: String = "type",
        }
    }
}

hyzmat_core::params! {
    /// Which updates.
    pub struct ListUpdates {
        into {
            /// Only this channel.
            channel: String,
        }
        optional {
            /// How many to return.
            limit: u32,
        }
    }
}

/// One published update.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct UpdateRow {
    /// Update id.
    pub id: String,
    /// Updates published together share it.
    pub group_id: String,
    /// Channel.
    pub channel: String,
    /// Platform.
    pub platform: Platform,
    /// Runtime version.
    pub runtime_version: String,
    /// Bundle or rollback.
    pub kind: UpdateKind,
    /// Served or halted.
    pub status: UpdateStatus,
    /// Share of devices that get it, 0 to 100.
    pub rollout_pct: i64,
    /// Critical update.
    pub critical: bool,
    /// Message.
    pub message: String,
    /// Commit it was built from.
    pub git_commit: Option<String>,
    /// Group it was copied from.
    pub republished_from: Option<String>,
    /// Who published it.
    pub created_by: Option<String>,
    /// RFC 3339 time.
    pub created_at: String,
}

/// One update of a new group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CreatedUpdate {
    /// Update id.
    pub id: String,
    /// Platform.
    pub platform: Platform,
    /// Runtime version.
    pub runtime_version: String,
    /// RFC 3339 time.
    pub created_at: String,
}

/// The updates made by one call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CreatedGroup {
    /// Group id.
    pub group_id: String,
    /// The updates.
    pub updates: Vec<CreatedUpdate>,
}

hyzmat_core::params! {
    /// An uploaded file.
    pub struct HashRef {
        required {
            /// SHA-256 of the file, base64url without padding.
            hash: String,
        }
    }
}

hyzmat_core::params! {
    /// The update of one platform.
    #[serde(rename_all = "camelCase")]
    pub struct PublishPlatform {
        required {
            /// Platform.
            platform: Platform,
            /// Runtime version.
            runtime_version: String,
            /// The JavaScript bundle.
            launch_asset: HashRef,
        }
        into {
            /// Overrides the top-level `expo_client` for this platform.
            expo_client: Value,
        }
        optional {
            /// Images, fonts and other files.
            assets: Vec<HashRef>,
        }
    }
}

hyzmat_core::params! {
    /// A text per language.
    pub struct LocalizedText {
        into {
            /// Turkmen.
            tk: String,
            /// Russian.
            ru: String,
            /// English.
            en: String,
        }
    }
}

hyzmat_core::params! {
    /// A new update.
    #[serde(rename_all = "camelCase")]
    pub struct PublishRequest {
        required {
            /// Channel.
            channel: String,
            /// One entry per platform.
            platforms: Vec<PublishPlatform>,
        }
        into {
            /// The app config the client shows as `Constants.expoConfig`.
            expo_client: Value,
            /// Message.
            message: String,
            /// Commit it was built from.
            git_commit: String,
            /// What is new, for users.
            release_notes: LocalizedText,
        }
        optional {
            /// Share of devices that get it, 0 to 100.
            rollout_pct: i64,
            /// Critical update.
            critical: bool,
            /// Silent push to devices that are offline. Default: on when `critical`.
            notify: bool,
        }
    }
}

hyzmat_core::params! {
    /// Copy a group of updates to another channel.
    #[serde(rename_all = "camelCase")]
    pub struct PromoteRequest {
        required {
            /// Group to copy.
            group_id: String,
            /// Channel to copy it to.
            to_channel: String,
        }
        optional {
            /// Silent push to devices that are offline.
            notify: bool,
        }
    }
}

/// Roll a channel back. Make it with [`to_group`](Self::to_group) or
/// [`embedded`](Self::embedded()).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RollbackRequest {
    /// Channel.
    pub channel: String,
    /// Group to go back to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_group_id: Option<String>,
    /// Go back to the bundle inside the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded: Option<bool>,
    /// Silent push to devices that are offline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify: Option<bool>,
}

impl RollbackRequest {
    /// Back to an earlier group of updates.
    pub fn to_group(channel: impl Into<String>, group_id: impl Into<String>) -> Self {
        Self {
            channel: channel.into(),
            to_group_id: Some(group_id.into()),
            embedded: None,
            notify: None,
        }
    }

    /// Back to the bundle inside the app.
    pub fn embedded(channel: impl Into<String>) -> Self {
        Self {
            channel: channel.into(),
            to_group_id: None,
            embedded: Some(true),
            notify: None,
        }
    }

    /// Silent push to devices that are offline.
    pub fn notify(mut self, notify: bool) -> Self {
        self.notify = Some(notify);
        self
    }
}

hyzmat_core::params! {
    /// Raise the rollout percent of a group.
    #[serde(rename_all = "camelCase")]
    pub struct RolloutRequest {
        required {
            /// Group.
            group_id: String,
            /// New percent, 0 to 100.
            pct: i64,
        }
    }
}

/// The new rollout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RolloutResult {
    /// Group.
    pub group_id: String,
    /// Percent.
    pub rollout_pct: i64,
}

hyzmat_core::params! {
    /// Stop a bad update.
    #[serde(rename_all = "camelCase")]
    pub struct HaltRequest {
        required {
            /// Group to stop.
            group_id: String,
        }
        into {
            /// Why; cut to 200 characters.
            reason: String,
        }
        optional {
            /// Silent push to devices that are offline.
            notify: bool,
        }
    }
}

/// What a halt did.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HaltResult {
    /// The stopped group.
    pub group_id: String,
    /// Updates created so devices move back.
    pub created: Vec<CreatedGroup>,
    /// Rollouts that no longer apply.
    pub superseded_rollouts: Vec<String>,
}

/// The code signing key of an app. `Debug` never shows the private key.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SigningKeyRequest {
    /// Private key, PEM.
    pub private_key_pem: String,
    /// Public key, PEM.
    pub public_key_pem: String,
    /// Certificate, PEM.
    pub certificate_pem: String,
    /// Key id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_id: Option<String>,
}

impl SigningKeyRequest {
    /// Creates it from the three PEM texts.
    pub fn new(
        private_key_pem: impl Into<String>,
        public_key_pem: impl Into<String>,
        certificate_pem: impl Into<String>,
    ) -> Self {
        Self {
            private_key_pem: private_key_pem.into(),
            public_key_pem: public_key_pem.into(),
            certificate_pem: certificate_pem.into(),
            key_id: None,
        }
    }

    /// Key id.
    pub fn key_id(mut self, id: impl Into<String>) -> Self {
        self.key_id = Some(id.into());
        self
    }
}

impl fmt::Debug for SigningKeyRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SigningKeyRequest")
            .field("key_id", &self.key_id)
            .finish_non_exhaustive()
    }
}

/// The stored signing key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SigningKeyResult {
    /// Key id.
    pub key_id: String,
    /// SHA-256 of the certificate.
    pub certificate_sha256: String,
}

/// A native build of an app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Build {
    /// Build id.
    pub id: i64,
    /// Platform.
    pub platform: Platform,
    /// Where it is installed from.
    pub distribution: Distribution,
    /// Version, like `1.4.0`.
    pub version: String,
    /// Build number.
    pub build_number: i64,
    /// Runtime version.
    pub runtime_version: Option<String>,
    /// Hash of the APK.
    pub apk_hash: Option<String>,
    /// Size in bytes.
    pub size: Option<i64>,
    /// Store page.
    pub store_url: Option<String>,
    /// Download address.
    pub url: Option<String>,
    /// What is new, by language.
    pub notes: Option<BTreeMap<String, String>>,
    /// Who registered it.
    pub created_by: Option<String>,
    /// RFC 3339 time.
    pub created_at: String,
}

/// Which builds are the latest and the oldest allowed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VersionPolicy {
    /// Platform.
    pub platform: Platform,
    /// Where it is installed from.
    pub distribution: Distribution,
    /// The latest build.
    pub latest: Option<Build>,
    /// Older builds must update.
    pub min_build_number: i64,
    /// QR code of the download page.
    pub qr_svg: Option<String>,
}

/// Builds and version policies of an app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BuildsPage {
    /// Builds.
    pub builds: Vec<Build>,
    /// Policies.
    pub policies: Vec<VersionPolicy>,
}

hyzmat_core::params! {
    /// A build to register.
    #[serde(rename_all = "camelCase")]
    pub struct AddBuildRequest {
        required {
            /// Platform.
            platform: Platform,
            /// Where it is installed from.
            distribution: Distribution,
            /// Version, like `1.4.0`.
            version: String,
            /// Build number.
            build_number: i64,
        }
        into {
            /// Runtime version.
            runtime_version: String,
            /// `https` store page. Required unless the distribution is `sideload`.
            store_url: String,
            /// An uploaded APK. Required for `sideload` (Android only).
            apk_hash: String,
            /// What is new, for users.
            notes: LocalizedText,
        }
        optional {
            /// Also make this build the minimum.
            min: bool,
        }
    }
}

hyzmat_core::params! {
    /// Set the latest and minimum build.
    ///
    /// `latest_build_id` has three states: not set keeps the current one, `.latest_build_id(Some(12))`
    /// changes it, `.latest_build_id(None)` removes it (sends `null`).
    #[serde(rename_all = "camelCase")]
    pub struct VersionPolicyRequest {
        required {
            /// Platform.
            platform: Platform,
            /// Where it is installed from.
            distribution: Distribution,
        }
        optional {
            /// Latest build: `Some(id)` sets it, `None` removes it.
            latest_build_id: Option<i64>,
            /// Older builds must update.
            min_build_number: i64,
        }
        local {
            /// Only count the devices this would affect, change nothing.
            preview: bool,
        }
    }
}

/// The new policy. With `preview`, only `affected` is set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VersionPolicyResult {
    /// Platform.
    pub platform: Option<Platform>,
    /// Where it is installed from.
    pub distribution: Option<Distribution>,
    /// The latest build.
    pub latest: Option<Build>,
    /// Older builds must update.
    pub min_build_number: Option<i64>,
    /// QR code of the download page.
    pub qr_svg: Option<String>,
    /// Devices seen in the last 30 days below the minimum.
    pub affected: i64,
}

hyzmat_core::params! {
    /// The app asking whether a newer build is out.
    pub struct GetVersion {
        required {
            /// Platform.
            platform: Platform,
            /// Installed build number.
            build: i64,
        }
        optional {
            /// Where the app was installed from.
            dist: Distribution,
        }
    }
}

/// The newest build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LatestVersion {
    /// Version.
    pub version: String,
    /// Build number.
    pub build: i64,
    /// Where to get it.
    pub url: Option<String>,
    /// What is new, by language.
    pub notes: Option<BTreeMap<String, String>>,
}

/// Whether a newer build is out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VersionInfo {
    /// The newest build.
    pub latest: Option<LatestVersion>,
    /// Older builds must update.
    pub min_build: i64,
    /// The installed build must update.
    pub required: bool,
    /// An update is offered.
    pub recommended: bool,
}

/// The title or body of a push: one text for every language, or one per language.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PushText {
    /// Used for all three languages.
    All(String),
    /// One per language.
    Localized(LocalizedText),
}

impl From<&str> for PushText {
    fn from(text: &str) -> Self {
        Self::All(text.to_owned())
    }
}

impl From<String> for PushText {
    fn from(text: String) -> Self {
        Self::All(text)
    }
}

impl From<LocalizedText> for PushText {
    fn from(text: LocalizedText) -> Self {
        Self::Localized(text)
    }
}

hyzmat_core::params! {
    /// Which devices get a push. Every set field narrows the list.
    #[serde(rename_all = "camelCase")]
    pub struct Segment {
        into {
            /// App versions, for example `>=1.3.0, <2.0.0`.
            app_versions: String,
        }
        optional {
            /// Platforms.
            platforms: Vec<Platform>,
            /// Channels.
            channels: Vec<String>,
            /// Runtime versions.
            runtimes: Vec<String>,
            /// Devices running these updates.
            update_ids: Vec<String>,
            /// Distributions.
            distributions: Vec<String>,
            /// Languages.
            locales: Vec<String>,
            /// Seen in this many days.
            active_within_days: i64,
            /// Client ids.
            client_ids: Vec<String>,
            /// Not the devices running these updates.
            exclude_update_ids: Vec<String>,
        }
    }
}

hyzmat_core::params! {
    /// A push notification. Title at most 100 characters, body at most 1000.
    #[serde(rename_all = "camelCase")]
    pub struct PushSendRequest {
        required {
            /// The app slug.
            app: String,
            /// Shown or silent.
            kind: PushKind,
        }
        into {
            /// Title.
            title: PushText,
            /// Text.
            body: PushText,
            /// Picture.
            image_url: String,
            /// Screen to open.
            deep_link: String,
            /// RFC 3339 time to send at.
            send_at: String,
            /// A newer push with the same id replaces the older one.
            collapse_id: String,
        }
        optional {
            /// Your own values for the app.
            data: BTreeMap<String, String>,
            /// Which devices.
            segment: Segment,
            /// Only these clients.
            client_ids: Vec<String>,
            /// Lifetime in seconds.
            ttl_s: i64,
            /// Deliver at once.
            urgent: bool,
            /// Marketing: only to users who agreed.
            marketing: bool,
        }
        local {
            /// `Idempotency-Key`, at most 100 characters; made for you when not set.
            idempotency_key: String,
        }
    }
}

/// The accepted push.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PushSendResult {
    /// Campaign id.
    pub campaign_id: i64,
}
