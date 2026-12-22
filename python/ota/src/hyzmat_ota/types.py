"""What the OTA API answers and accepts. Every type is a plain `dict` at run time.

Field names are the API's own, so they are camelCase.
"""

from collections.abc import Mapping, Sequence
from typing import Any, Literal, TypeAlias

from typing_extensions import NotRequired, TypedDict

Platform: TypeAlias = Literal["ios", "android"]
Distribution: TypeAlias = Literal["appstore", "testflight", "play", "sideload"]
Scope: TypeAlias = Literal["publish", "read", "keys", "push"]
PushKind: TypeAlias = Literal["visible", "silent"]


class Localized(TypedDict):
    """A text per language."""

    tk: NotRequired[str]
    ru: NotRequired[str]
    en: NotRequired[str]


PushText: TypeAlias = str | Localized
"""One text for everyone, or one per language."""


class TokenInfo(TypedDict):
    """The name, app and scopes of a token."""

    name: str
    app: str | None
    """None for an account token."""
    scopes: list[Scope]


class AssetCheckResult(TypedDict):
    """The files the server does not have yet."""

    missing: list[str]


class UpdateRow(TypedDict):
    """One update of one platform."""

    id: str
    groupId: str
    channel: str
    platform: Platform
    runtimeVersion: str
    kind: Literal["bundle", "rollback"]
    status: Literal["active", "halted"]
    rolloutPct: int
    critical: bool
    message: str
    gitCommit: str | None
    republishedFrom: str | None
    createdBy: str | None
    createdAt: str


class HashRef(TypedDict):
    """An uploaded file."""

    hash: str
    """SHA-256 of the file, base64url without padding."""


class PublishPlatform(TypedDict):
    """The files of one platform of an update."""

    platform: Platform
    runtimeVersion: str
    launchAsset: HashRef
    assets: NotRequired[Sequence[HashRef]]
    expoClient: NotRequired[Mapping[str, Any]]
    """Overrides the top-level `expoClient` for this platform."""


class CreatedUpdate(TypedDict):
    """One new update."""

    id: str
    platform: Platform
    runtimeVersion: str
    createdAt: str


class CreatedGroup(TypedDict):
    """The updates one call made."""

    groupId: str
    updates: list[CreatedUpdate]


class RolloutResult(TypedDict):
    """The new rollout percent."""

    groupId: str
    rolloutPct: int


class HaltResult(TypedDict):
    """What halting an update did."""

    groupId: str
    created: list[CreatedGroup]
    """Updates created so devices move back."""
    supersededRollouts: list[str]


class SigningKeyResult(TypedDict):
    """The stored signing key."""

    keyId: str
    certificateSha256: str


class Build(TypedDict):
    """A store or APK build of an app."""

    id: int
    platform: Platform
    distribution: Distribution
    version: str
    buildNumber: int
    runtimeVersion: str | None
    apkHash: str | None
    size: int | None
    storeUrl: str | None
    url: str | None
    notes: dict[str, str] | None
    createdBy: str | None
    createdAt: str


class VersionPolicy(TypedDict):
    """The latest and minimum build of one platform and store."""

    platform: Platform
    distribution: Distribution
    latest: Build | None
    minBuildNumber: int
    qrSvg: str | None


class BuildsPage(TypedDict):
    """Builds and version policies of an app."""

    builds: list[Build]
    policies: list[VersionPolicy]


class VersionPolicyResult(TypedDict):
    """The new policy. With `preview`, only `affected` is sent."""

    platform: NotRequired[Platform]
    distribution: NotRequired[Distribution]
    latest: NotRequired[Build | None]
    minBuildNumber: NotRequired[int]
    qrSvg: NotRequired[str | None]
    affected: int
    """Devices seen in the last 30 days below the minimum."""


class LatestVersion(TypedDict):
    """The newest build of a store."""

    version: str
    build: int
    url: str | None
    notes: dict[str, str] | None


class VersionInfo(TypedDict):
    """Whether an installed app should or must update from the store."""

    latest: LatestVersion | None
    minBuild: int
    required: bool
    recommended: bool


class Segment(TypedDict):
    """Which devices get a push."""

    platforms: NotRequired[Sequence[Platform]]
    channels: NotRequired[Sequence[str]]
    runtimes: NotRequired[Sequence[str]]
    appVersions: NotRequired[str]
    """For example `>=1.3.0, <2.0.0`."""
    updateIds: NotRequired[Sequence[str]]
    distributions: NotRequired[Sequence[str]]
    locales: NotRequired[Sequence[str]]
    activeWithinDays: NotRequired[int]
    clientIds: NotRequired[Sequence[str]]
    excludeUpdateIds: NotRequired[Sequence[str]]


class PushSendResult(TypedDict):
    """The push campaign that was made."""

    campaignId: int
