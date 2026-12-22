use hyzmat_core::{Call, Core, HyzmatError, Page, Pager, idempotency_key, segment};

use crate::{
    CreateWebhook, Delivery, Device, ListMessages, Message, MessagePage, SendMessage,
    UpdateWebhook, Webhook,
};

/// Send, list, read, cancel and retry messages.
#[derive(Debug, Clone, Copy)]
pub struct Messages<'a> {
    pub(crate) core: &'a Core,
}

impl Messages<'_> {
    /// Queue an SMS. Safe to retry: an `Idempotency-Key` is made for you when you set none.
    pub async fn send(&self, message: SendMessage) -> Result<Message, HyzmatError> {
        let key = message
            .idempotency_key
            .clone()
            .unwrap_or_else(idempotency_key);
        let call = Call::post("/messages").json(&message)?.idempotency_key(key);
        self.core.json(call).await
    }

    /// One page of sent and received messages, newest first. With `after` it reads forward.
    pub async fn list(&self, params: ListMessages) -> Result<MessagePage, HyzmatError> {
        list_messages(self.core, &params).await
    }

    /// All messages of [`list`](Self::list), page by page.
    ///
    /// Newest first; with `after` set, oldest first from there until nothing new is left.
    pub fn iterate(&self, params: ListMessages) -> Pager<Message> {
        let core = self.core.clone();
        let forward = params.after.is_some();
        let start = if forward {
            params.after.clone()
        } else {
            params.before.clone()
        };
        Pager::new(start, move |cursor| {
            let core = core.clone();
            let mut params = params.clone();
            if forward {
                params.after = cursor;
            } else {
                params.before = cursor;
            }
            async move {
                let page = list_messages(&core, &params).await?;
                let next = if forward {
                    page.next_after.filter(|_| !page.messages.is_empty())
                } else {
                    page.next_before
                };
                Ok::<_, HyzmatError>(Page {
                    items: page.messages,
                    next,
                })
            }
        })
    }

    /// Get one message.
    pub async fn get(&self, id: &str) -> Result<Message, HyzmatError> {
        let path = format!("/messages/{}", segment(id));
        self.core.json(Call::get(path)).await
    }

    /// Cancel a message that is still waiting in the queue.
    pub async fn cancel(&self, id: &str) -> Result<Message, HyzmatError> {
        let path = format!("/messages/{}/cancel", segment(id));
        self.core.json(Call::post(path)).await
    }

    /// Queue a failed or expired message again.
    pub async fn retry(&self, id: &str) -> Result<Message, HyzmatError> {
        let path = format!("/messages/{}/retry", segment(id));
        self.core.json(Call::post(path)).await
    }
}

async fn list_messages(core: &Core, params: &ListMessages) -> Result<MessagePage, HyzmatError> {
    core.json(Call::get("/messages").query(params)?).await
}

/// The phones linked to the project.
#[derive(Debug, Clone, Copy)]
pub struct Devices<'a> {
    pub(crate) core: &'a Core,
}

impl Devices<'_> {
    /// Phones linked to this project.
    pub async fn list(&self) -> Result<Vec<Device>, HyzmatError> {
        self.core.json(Call::get("/devices")).await
    }

    /// One phone linked to this project.
    pub async fn get(&self, id: i64) -> Result<Device, HyzmatError> {
        self.core.json(Call::get(format!("/devices/{id}"))).await
    }
}

/// The webhooks of the project.
#[derive(Debug, Clone, Copy)]
pub struct Webhooks<'a> {
    pub(crate) core: &'a Core,
}

impl Webhooks<'_> {
    /// The project's webhooks.
    pub async fn list(&self) -> Result<Vec<Webhook>, HyzmatError> {
        self.core.json(Call::get("/webhooks")).await
    }

    /// Add a webhook. The answer is the only one that carries the signing secret.
    pub async fn create(&self, webhook: CreateWebhook) -> Result<Webhook, HyzmatError> {
        let call = Call::post("/webhooks").json(&webhook)?;
        self.core.json(call).await
    }

    /// Change a webhook.
    pub async fn update(&self, id: i64, changes: UpdateWebhook) -> Result<Webhook, HyzmatError> {
        let call = Call::patch(format!("/webhooks/{id}")).json(&changes)?;
        self.core.json(call).await
    }

    /// Delete a webhook.
    pub async fn delete(&self, id: i64) -> Result<(), HyzmatError> {
        self.core
            .empty(Call::delete(format!("/webhooks/{id}")))
            .await
    }

    /// Send a test event.
    pub async fn test(&self, id: i64) -> Result<(), HyzmatError> {
        self.core
            .empty(Call::post(format!("/webhooks/{id}/test")))
            .await
    }

    /// What was sent to a webhook.
    pub async fn deliveries(&self, id: i64) -> Result<Vec<Delivery>, HyzmatError> {
        let path = format!("/webhooks/{id}/deliveries");
        self.core.json(Call::get(path)).await
    }
}
