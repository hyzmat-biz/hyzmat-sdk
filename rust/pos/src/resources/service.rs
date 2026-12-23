use std::time::{Duration, Instant};

use hyzmat_core::{Call, HyzmatError, pause, segment};
use serde_json::json;

use super::{Handle, lists};
use crate::{
    ChangePage, Command, CommandStatus, Delivery, Link, LinkPut, LinkResource, List, ListChanges,
    ListCommands, ListLinks, Sale, SandboxSaleCreate, SandboxTill, Shop, ShopUpdate, Webhook,
    WebhookCreate, WebhookUpdate,
};

/// The longest the server keeps one question open, in seconds.
const LONGEST_WAIT: u64 = 20;
/// How long [`Commands::wait_for`] waits.
const USUAL_WAIT: Duration = Duration::from_secs(60);

/// The shops of the company.
#[derive(Debug, Clone)]
pub struct Shops<'a>(pub(crate) Handle<'a>);

impl Shops<'_> {
    /// The shops this key sees.
    pub async fn list(&self) -> Result<Vec<Shop>, HyzmatError> {
        let page: List<Shop> = self.0.get("/shops".to_owned()).await?;
        Ok(page.data)
    }

    /// One shop.
    pub async fn get(&self, id: &str) -> Result<Shop, HyzmatError> {
        self.0.get(format!("/shops/{}", segment(id))).await
    }

    /// Sets how much of each product is never offered online.
    pub async fn update(&self, id: &str, changes: ShopUpdate) -> Result<Shop, HyzmatError> {
        let call = Call::patch(format!("/shops/{}", segment(id))).json(&changes)?;
        self.0.core.json(call).await
    }
}

/// What changed in the shops.
#[derive(Debug, Clone)]
pub struct Changes<'a>(pub(crate) Handle<'a>);

impl Changes<'_> {
    /// What changed since the cursor, oldest first. Without a cursor the answer is empty and
    /// `next_cursor` is now.
    ///
    /// Keep `next_cursor` after you worked off a page and ask with it next time; with `has_more` ask
    /// at once. With `resync` some changes are missing: read the lists again, then go on.
    pub async fn list(&self, params: ListChanges) -> Result<ChangePage, HyzmatError> {
        self.0
            .core
            .json(Call::get("/changes").query(&params)?)
            .await
    }
}

/// Changes on their way to the tills.
#[derive(Debug, Clone)]
pub struct Commands<'a>(pub(crate) Handle<'a>);

impl Commands<'_> {
    lists!("/commands", Command, ListCommands);

    /// How far a command is.
    pub async fn get(&self, id: &str) -> Result<Command, HyzmatError> {
        self.0.get(format!("/commands/{}", segment(id))).await
    }

    /// Waits up to a minute until the till has answered and gives the command back: `Done`,
    /// `Rejected` (see `problem`) or `Expired`.
    ///
    /// When the time is over it is still `Waiting`: the till is off or has no internet, and does it
    /// later. When Hyzmat itself does not answer, the usual retries come on top of the time.
    pub async fn wait_for(&self, id: &str) -> Result<Command, HyzmatError> {
        self.wait_for_up_to(id, USUAL_WAIT).await
    }

    /// The same as [`wait_for`](Self::wait_for) with a time of your choice.
    pub async fn wait_for_up_to(&self, id: &str, time: Duration) -> Result<Command, HyzmatError> {
        let path = format!("/commands/{}", segment(id));
        let start = Instant::now();
        loop {
            let asked = Instant::now();
            let left = time.saturating_sub(start.elapsed());
            let wait = left.as_millis().div_ceil(1000).min(LONGEST_WAIT.into()) as u64;
            // The question stays open for a while, so it needs more time than other requests.
            let call = Call::get(&path)
                .query(&json!({ "wait": wait }))?
                .timeout(Duration::from_secs(wait + 15));
            let command: Command = self.0.core.json(call).await?;
            let left = time.saturating_sub(start.elapsed());
            if command.status != CommandStatus::Waiting || left.is_zero() {
                return Ok(command);
            }
            pause(
                Duration::from_secs(1)
                    .saturating_sub(asked.elapsed())
                    .min(left),
            )
            .await;
        }
    }
}

/// Your ids for the things of the shops.
#[derive(Debug, Clone)]
pub struct Links<'a>(pub(crate) Handle<'a>);

impl Links<'_> {
    lists!("/links", Link, ListLinks);

    /// Ties your id to a thing of a shop. The same link again changes nothing.
    pub async fn put(&self, link: LinkPut) -> Result<Link, HyzmatError> {
        self.0.core.json(Call::put("/links").json(&link)?).await
    }

    /// Takes a link away. The thing itself stays.
    pub async fn delete(
        &self,
        resource: impl Into<LinkResource>,
        external_id: &str,
        shop_id: &str,
    ) -> Result<(), HyzmatError> {
        let resource: LinkResource = resource.into();
        let path = format!("/links/{}/{}", segment(resource), segment(external_id));
        let call = Call::delete(path).query(&json!({ "shop_id": shop_id }))?;
        self.0.core.empty(call).await
    }
}

/// Where Hyzmat tells your server what happened.
#[derive(Debug, Clone)]
pub struct Webhooks<'a>(pub(crate) Handle<'a>);

impl Webhooks<'_> {
    /// The webhooks of this key.
    pub async fn list(&self) -> Result<Vec<Webhook>, HyzmatError> {
        self.0.get("/webhooks".to_owned()).await
    }

    /// One webhook.
    pub async fn get(&self, id: &str) -> Result<Webhook, HyzmatError> {
        self.0.get(format!("/webhooks/{}", segment(id))).await
    }

    /// Adds a webhook. Only this answer holds the signing `secret`: store it.
    pub async fn create(&self, webhook: WebhookCreate) -> Result<Webhook, HyzmatError> {
        self.0
            .core
            .json(Call::post("/webhooks").json(&webhook)?)
            .await
    }

    /// Changes a webhook.
    pub async fn update(&self, id: &str, changes: WebhookUpdate) -> Result<Webhook, HyzmatError> {
        let call = Call::patch(format!("/webhooks/{}", segment(id))).json(&changes)?;
        self.0.core.json(call).await
    }

    /// Deletes a webhook.
    pub async fn delete(&self, id: &str) -> Result<(), HyzmatError> {
        let path = format!("/webhooks/{}", segment(id));
        self.0.core.empty(Call::delete(path)).await
    }

    /// Sends a `webhook.test` event to the address.
    pub async fn test(&self, id: &str) -> Result<(), HyzmatError> {
        let path = format!("/webhooks/{}/test", segment(id));
        self.0.core.empty(Call::post(path)).await
    }

    /// What was sent in the last 30 days, newest first: up to 200, or 50 without a limit.
    pub async fn deliveries(
        &self,
        id: &str,
        limit: Option<i64>,
    ) -> Result<Vec<Delivery>, HyzmatError> {
        let path = format!("/webhooks/{}/deliveries", segment(id));
        let call = Call::get(path).query(&json!({ "limit": limit }))?;
        self.0.core.json(call).await
    }
}

/// A simulated till to try things with. Only for keys that start with `hzp_test_`.
#[derive(Debug, Clone)]
pub struct Sandbox<'a>(pub(crate) Handle<'a>);

impl Sandbox<'_> {
    /// How the till behaves.
    pub async fn till(&self) -> Result<SandboxTill, HyzmatError> {
        self.0.get("/sandbox/till".to_owned()).await
    }

    /// Turns the till off and on, and says what it does with new orders.
    pub async fn set_till(&self, till: SandboxTill) -> Result<SandboxTill, HyzmatError> {
        self.0
            .core
            .json(Call::put("/sandbox/till").json(&till)?)
            .await
    }

    /// Sells something at the till, as a cashier would.
    pub async fn sale(&self, body: SandboxSaleCreate) -> Result<Sale, HyzmatError> {
        self.0
            .core
            .json(Call::post("/sandbox/sales").json(&body)?)
            .await
    }

    /// Puts the sandbox back to how it began.
    pub async fn reset(&self) -> Result<(), HyzmatError> {
        self.0.core.empty(Call::post("/sandbox/reset")).await
    }
}
