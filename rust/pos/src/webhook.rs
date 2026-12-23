use std::time::Duration;

use hyzmat_core::{HyzmatError, WebhookHeaders};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    Category, Command, Customer, Gone, Order, Origin, Product, ProductGroup, Refund, Resync, Sale,
    StockLevel, TestEvent,
};

/// An event of a webhook.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WebhookEvent {
    /// The name, for example `product.changed`.
    pub event: String,
    /// Grows with every try of this webhook. Keep the highest per thing and skip lower ones.
    pub sequence: i64,
    /// When it happened.
    pub created_at: String,
    /// The shop, when it is about one.
    pub shop_id: Option<String>,
    /// The program that asked for the change. `None`: a person did it. Skip your own.
    pub origin: Option<Origin>,
    /// What it is about.
    pub data: EventData,
}

/// What an event is about. `created` and `changed` carry the whole thing, `deleted` only its id.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[allow(clippy::large_enum_variant, missing_docs)]
pub enum EventData {
    Product(Product),
    ProductGroup(ProductGroup),
    Category(Category),
    Customer(Customer),
    Sale(Sale),
    Refund(Refund),
    Order(Order),
    /// `*.deleted`
    Gone(Gone),
    /// `stock.changed`
    Stock(StockLevel),
    /// `command.finished`
    Command(Command),
    /// `resync`: some events are missing. Read the lists again.
    Resync(Resync),
    /// `webhook.test`
    Test(TestEvent),
    /// An event, or a shape of its data, that this version of the SDK does not know.
    Unknown(Value),
}

impl EventData {
    fn read(event: &str, data: Value) -> Self {
        fn typed<T: DeserializeOwned>(data: &Value, of: fn(T) -> EventData) -> Option<EventData> {
            T::deserialize(data).ok().map(of)
        }
        let (thing, what) = event.split_once('.').unwrap_or((event, ""));
        let known = match (thing, what) {
            (_, "deleted") => typed(&data, Self::Gone),
            ("product", _) => typed(&data, Self::Product),
            ("product_group", _) => typed(&data, Self::ProductGroup),
            ("category", _) => typed(&data, Self::Category),
            ("customer", _) => typed(&data, Self::Customer),
            ("sale", _) => typed(&data, Self::Sale),
            ("refund", _) => typed(&data, Self::Refund),
            ("order", _) => typed(&data, Self::Order),
            ("stock", _) => typed(&data, Self::Stock),
            ("command", _) => typed(&data, Self::Command),
            ("resync", _) => typed(&data, Self::Resync),
            ("webhook", _) => typed(&data, Self::Test),
            _ => None,
        };
        known.unwrap_or(Self::Unknown(data))
    }
}

#[derive(Deserialize)]
struct Envelope {
    event: String,
    #[serde(default)]
    sequence: i64,
    created_at: String,
    #[serde(default)]
    shop_id: Option<String>,
    #[serde(default)]
    origin: Option<Origin>,
    #[serde(default)]
    data: Value,
}

/// Checks that a webhook really comes from Hyzmat and returns its event.
///
/// Pass the body exactly as it arrived (not parsed JSON), the request headers, the webhook secret and
/// how old it may be, usually [`DEFAULT_TOLERANCE`](crate::DEFAULT_TOLERANCE).
/// Fails with code `invalid_signature`.
pub fn verify_webhook<H: WebhookHeaders + ?Sized>(
    raw_body: impl AsRef<[u8]>,
    headers: &H,
    secret: &str,
    tolerance: Duration,
) -> Result<WebhookEvent, HyzmatError> {
    let body = raw_body.as_ref();
    hyzmat_core::verify_webhook(body, headers, secret, tolerance)?;
    let envelope: Envelope = serde_json::from_slice(body).map_err(|error| {
        let message = "The webhook body is not a Hyzmat event.";
        HyzmatError::new(0, "invalid_payload", message).with_source(error)
    })?;
    Ok(WebhookEvent {
        data: EventData::read(&envelope.event, envelope.data),
        event: envelope.event,
        sequence: envelope.sequence,
        created_at: envelope.created_at,
        shop_id: envelope.shop_id,
        origin: envelope.origin,
    })
}
