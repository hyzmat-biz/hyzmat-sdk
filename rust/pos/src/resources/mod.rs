use hyzmat_core::{Call, Core, HyzmatError, Page, Pager, idempotency_key};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Command, List};

mod catalog;
mod service;
mod trade;

pub use catalog::{Categories, Customers, ProductGroups, Products};
pub use service::{Changes, Commands, Links, Sandbox, Shops, Webhooks};
pub use trade::{Orders, Refunds, Sales, Stock};

/// What the methods of one resource need.
#[derive(Debug, Clone)]
pub(crate) struct Handle<'a> {
    pub core: &'a Core,
    /// The key of its writes; each write makes its own when there is none.
    pub key: Option<String>,
}

impl Handle<'_> {
    /// A write that a till carries out. Its key makes it safe to send again.
    pub async fn write(&self, call: Call) -> Result<Command, HyzmatError> {
        let key = match self.key.as_deref() {
            None => idempotency_key(),
            Some(own) if own.trim().is_empty() => idempotency_key(),
            Some(own) if own.len() <= 128 && own.bytes().all(|b| matches!(b, b' '..=b'~')) => {
                own.to_owned()
            }
            Some(_) => {
                return Err(HyzmatError::new(
                    0,
                    "invalid_argument",
                    "The idempotency key must be up to 128 printable ASCII characters.",
                ));
            }
        };
        self.core.json(call.idempotency_key(key)).await
    }

    pub async fn get<T: DeserializeOwned>(&self, path: String) -> Result<T, HyzmatError> {
        self.core.json(Call::get(path)).await
    }

    pub async fn list<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &impl Serialize,
    ) -> Result<List<T>, HyzmatError> {
        self.core.json(Call::get(path).query(params)?).await
    }

    /// Walks all pages. `with` puts the cursor of a page into the question.
    pub fn pages<T, P>(
        &self,
        path: &'static str,
        params: P,
        with: impl Fn(P, String) -> P + Send + 'static,
    ) -> Pager<T>
    where
        T: DeserializeOwned + Send + 'static,
        P: Serialize + Clone + Send + Sync + 'static,
    {
        let core = self.core.clone();
        Pager::new(None, move |cursor| {
            let params = match cursor {
                Some(cursor) => with(params.clone(), cursor),
                None => params.clone(),
            };
            page(core.clone(), path, params)
        })
    }
}

async fn page<T, P>(core: Core, path: &'static str, params: P) -> Result<Page<T>, HyzmatError>
where
    T: DeserializeOwned + Send,
    P: Serialize + Send + Sync,
{
    let call = Call::get(path).query(&params)?;
    let List { data, next_cursor } = core.json(call).await?;
    Ok(Page {
        items: data,
        next: next_cursor,
    })
}

/// `list` and `iterate` of a resource.
macro_rules! lists {
    ($path:literal, $item:ty, $params:ty) => {
        /// One page.
        pub async fn list(&self, params: $params) -> Result<$crate::List<$item>, HyzmatError> {
            self.0.list($path, &params).await
        }

        /// Everything of [`list`](Self::list), page by page.
        pub fn iterate(&self, params: $params) -> hyzmat_core::Pager<$item> {
            self.0
                .pages($path, params, |params, cursor| params.cursor(cursor))
        }
    };
}
pub(crate) use lists;

/// The own key of the writes of a resource.
macro_rules! own_key {
    () => {
        /// Sends the write with this key instead of a new one: `pos.products().idempotency_key("a")
        /// .update(id, changes)`. The same key does a change only once, also after a restart of your
        /// program, so take the resource anew for each change. Up to 128 printable ASCII characters.
        pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
            self.0.key = Some(key.into());
            self
        }
    };
}
pub(crate) use own_key;
