use hyzmat_core::{Call, HyzmatError, idempotency_key, reqwest, segment};

use crate::{
    AddBuildRequest, AssetCheckResult, AssetToCheck, AssetUpload, Build, BuildsPage, CreatedGroup,
    GetVersion, HaltRequest, HaltResult, HyzmatOta, ListUpdates, PromoteRequest, PublishRequest,
    PushSendRequest, PushSendResult, RollbackRequest, RolloutRequest, RolloutResult,
    SigningKeyRequest, SigningKeyResult, UpdateRow, VersionInfo, VersionPolicyRequest,
    VersionPolicyResult,
};

impl HyzmatOta {
    /// Publish and steer over-the-air updates.
    pub fn updates(&self) -> Updates<'_> {
        Updates { ota: self }
    }

    /// The files of updates.
    pub fn assets(&self) -> Assets<'_> {
        Assets { ota: self }
    }

    /// Native app builds.
    pub fn builds(&self) -> Builds<'_> {
        Builds { ota: self }
    }

    /// Latest and minimum builds.
    pub fn versions(&self) -> Versions<'_> {
        Versions { ota: self }
    }

    /// The code signing key.
    pub fn signing(&self) -> Signing<'_> {
        Signing { ota: self }
    }

    /// Push notifications.
    pub fn push(&self) -> Push<'_> {
        Push { ota: self }
    }
}

/// Publish and steer over-the-air updates.
#[derive(Debug, Clone, Copy)]
pub struct Updates<'a> {
    ota: &'a HyzmatOta,
}

impl Updates<'_> {
    /// List updates.
    pub async fn list(&self, params: ListUpdates) -> Result<Vec<UpdateRow>, HyzmatError> {
        let path = self.ota.publish_path("/updates").await?;
        self.ota.core.json(Call::get(path).query(&params)?).await
    }

    /// Publish an update.
    pub async fn publish(&self, update: PublishRequest) -> Result<CreatedGroup, HyzmatError> {
        let path = self.ota.publish_path("/updates").await?;
        self.ota.core.json(Call::post(path).json(&update)?).await
    }

    /// Copy an update to another channel.
    pub async fn promote(&self, promote: PromoteRequest) -> Result<CreatedGroup, HyzmatError> {
        let path = self.ota.publish_path("/promote").await?;
        self.ota.core.json(Call::post(path).json(&promote)?).await
    }

    /// Roll a channel back.
    pub async fn rollback(&self, rollback: RollbackRequest) -> Result<CreatedGroup, HyzmatError> {
        let path = self.ota.publish_path("/rollback").await?;
        self.ota.core.json(Call::post(path).json(&rollback)?).await
    }

    /// Raise the rollout percent.
    pub async fn rollout(&self, rollout: RolloutRequest) -> Result<RolloutResult, HyzmatError> {
        let path = self.ota.publish_path("/rollout").await?;
        self.ota.core.json(Call::post(path).json(&rollout)?).await
    }

    /// Stop a bad update.
    pub async fn halt(&self, halt: HaltRequest) -> Result<HaltResult, HyzmatError> {
        let path = self.ota.publish_path("/halt").await?;
        self.ota.core.json(Call::post(path).json(&halt)?).await
    }
}

/// The files of updates.
#[derive(Debug, Clone, Copy)]
pub struct Assets<'a> {
    ota: &'a HyzmatOta,
}

impl Assets<'_> {
    /// Find which files the server does not have yet, by their hashes.
    pub async fn check(
        &self,
        assets: impl IntoIterator<Item = impl Into<AssetToCheck>>,
    ) -> Result<AssetCheckResult, HyzmatError> {
        let assets: Vec<AssetToCheck> = assets.into_iter().map(Into::into).collect();
        let body = serde_json::json!({ "assets": assets });
        let path = self.ota.publish_path("/assets/check").await?;
        self.ota.core.json(Call::post(path).json(&body)?).await
    }

    /// Upload a file. `hash` is its SHA-256, base64url without padding.
    pub async fn upload(
        &self,
        hash: &str,
        data: impl Into<reqwest::Body>,
        options: AssetUpload,
    ) -> Result<(), HyzmatError> {
        let path = format!("/publish/assets/{}", segment(hash));
        let call = Call::put(path)
            .query(&options)?
            .body(data, "application/octet-stream");
        self.ota.core.empty(call).await
    }
}

/// Native app builds.
#[derive(Debug, Clone, Copy)]
pub struct Builds<'a> {
    ota: &'a HyzmatOta,
}

impl Builds<'_> {
    /// List app builds and version policies.
    pub async fn list(&self) -> Result<BuildsPage, HyzmatError> {
        let path = self.ota.publish_path("/builds").await?;
        self.ota.core.json(Call::get(path)).await
    }

    /// Register a build.
    pub async fn add(&self, build: AddBuildRequest) -> Result<Build, HyzmatError> {
        let path = self.ota.publish_path("/builds").await?;
        self.ota.core.json(Call::post(path).json(&build)?).await
    }
}

/// Latest and minimum builds.
#[derive(Debug, Clone, Copy)]
pub struct Versions<'a> {
    ota: &'a HyzmatOta,
}

impl Versions<'_> {
    /// Set the latest and minimum build.
    pub async fn set_policy(
        &self,
        policy: VersionPolicyRequest,
    ) -> Result<VersionPolicyResult, HyzmatError> {
        let path = self.ota.publish_path("/version-policy").await?;
        let mut call = Call::put(path).json(&policy)?;
        if policy.preview == Some(true) {
            call = call.query(&serde_json::json!({ "preview": 1 }))?;
        }
        self.ota.core.json(call).await
    }

    /// Is a newer app build out?
    pub async fn get(&self, params: GetVersion) -> Result<VersionInfo, HyzmatError> {
        let path = format!("/ota/{}/version", segment(self.ota.app().await?));
        self.ota.core.json(Call::get(path).query(&params)?).await
    }
}

/// The code signing key.
#[derive(Debug, Clone, Copy)]
pub struct Signing<'a> {
    ota: &'a HyzmatOta,
}

impl Signing<'_> {
    /// Upload the signing key.
    pub async fn set(&self, key: SigningKeyRequest) -> Result<SigningKeyResult, HyzmatError> {
        let path = self.ota.publish_path("/signing").await?;
        self.ota.core.json(Call::put(path).json(&key)?).await
    }
}

/// Push notifications.
#[derive(Debug, Clone, Copy)]
pub struct Push<'a> {
    ota: &'a HyzmatOta,
}

impl Push<'_> {
    /// Send a push notification. Safe to retry: an `Idempotency-Key` is made for you when you set
    /// none.
    pub async fn send(&self, push: PushSendRequest) -> Result<PushSendResult, HyzmatError> {
        let key = push.idempotency_key.clone().unwrap_or_else(idempotency_key);
        let call = Call::post("/push/send").json(&push)?.idempotency_key(key);
        self.ota.core.json(call).await
    }
}
