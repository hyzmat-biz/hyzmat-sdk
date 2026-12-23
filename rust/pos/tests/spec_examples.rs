//! The types and the paths of this crate fit `spec/pos.json`.
//! Not part of the published package: the spec is outside the crate.

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use hyzmat_pos::serde_json::{self, Value, json};
use hyzmat_pos::*;
use hyzmat_test_support::{Answer, Server, sign};
use serde::de::DeserializeOwned;

fn spec() -> Value {
    serde_json::from_str(include_str!("../../../spec/pos.json")).expect("spec/pos.json")
}

fn decode<T: DeserializeOwned>(operation: &str, example: &Value) {
    if let Err(error) = serde_json::from_value::<T>(example.clone()) {
        panic!("{operation}: {error}");
    }
}

fn check(id: &str, example: &Value) {
    match id {
        "getKey" => decode::<Key>(id, example),
        "listShops" => decode::<List<Shop>>(id, example),
        "getShop" | "updateShop" => decode::<Shop>(id, example),
        "listProducts" => decode::<List<Product>>(id, example),
        "getProduct" => decode::<Product>(id, example),
        "listProductGroups" => decode::<List<ProductGroup>>(id, example),
        "getProductGroup" => decode::<ProductGroup>(id, example),
        "listCategories" => decode::<List<Category>>(id, example),
        "getCategory" => decode::<Category>(id, example),
        "listStock" => decode::<List<StockLevel>>(id, example),
        "getStock" => decode::<StockLevel>(id, example),
        "listCustomers" => decode::<List<Customer>>(id, example),
        "getCustomer" => decode::<Customer>(id, example),
        "listSales" => decode::<List<Sale>>(id, example),
        "getSale" | "createSandboxSale" => decode::<Sale>(id, example),
        "listRefunds" => decode::<List<Refund>>(id, example),
        "getRefund" => decode::<Refund>(id, example),
        "listOrders" => decode::<List<Order>>(id, example),
        "getOrder" => decode::<Order>(id, example),
        "listChanges" => decode::<ChangePage>(id, example),
        "listCommands" => decode::<List<Command>>(id, example),
        "listLinks" => decode::<List<Link>>(id, example),
        "putLink" => decode::<Link>(id, example),
        "listWebhooks" => decode::<Vec<Webhook>>(id, example),
        "createWebhook" | "getWebhook" | "updateWebhook" => decode::<Webhook>(id, example),
        "listWebhookDeliveries" => decode::<Vec<Delivery>>(id, example),
        "getSandboxTill" | "setSandboxTill" => decode::<SandboxTill>(id, example),
        // The rest are changes for a till. An unknown operation fails here too.
        _ => decode::<Command>(id, example),
    }
}

#[test]
fn decodes_every_answer_example() {
    let spec = spec();
    let mut checked = 0;
    for path in spec["paths"].as_object().unwrap().values() {
        for operation in path.as_object().unwrap().values() {
            let Some(id) = operation["operationId"].as_str() else {
                continue;
            };
            for (status, response) in operation["responses"].as_object().unwrap() {
                let example = &response["content"]["application/json"]["example"];
                if status.starts_with('2') && !example.is_null() {
                    check(id, example);
                    checked += 1;
                }
            }
        }
    }
    assert!(checked >= 50, "only {checked} examples found");
}

#[test]
fn types_every_webhook_example() {
    let spec = spec();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let hooks = spec["webhooks"].as_object().unwrap();
    assert!(hooks.len() >= 23);
    for (name, webhook) in hooks {
        let content = &webhook["post"]["requestBody"]["content"]["application/json"];
        let example = &content["example"];
        let body = example.to_string();
        let headers = [
            ("x-hyzmat-timestamp", now.to_string()),
            ("x-hyzmat-signature", sign("whsec_test", now, &body)),
        ];
        let event = verify_webhook(&body, &headers, "whsec_test", DEFAULT_TOLERANCE).unwrap();
        assert_eq!(&event.event, name);
        assert_eq!(json!(event.sequence), example["sequence"]);
        assert_eq!(json!(event.shop_id), example["shop_id"]);
        assert_eq!(event.origin.is_some(), !example["origin"].is_null());
        assert!(
            !matches!(event.data, EventData::Unknown(_)),
            "{name}: {event:?}"
        );
        let wrong = verify_webhook(&body, &headers, "other", DEFAULT_TOLERANCE).unwrap_err();
        assert_eq!(wrong.code(), "invalid_signature");
    }
}

#[tokio::test]
#[allow(clippy::too_many_lines)]
async fn has_a_method_for_every_operation_on_its_real_path() {
    // The answers do not matter here, only where the requests go.
    let server = Server::start(vec![Answer::json(400, json!({}))]).await;
    let pos = HyzmatPos::builder()
        .api_key("k")
        .base_url(server.url())
        .build()
        .unwrap();
    let id = "a/b";
    macro_rules! send {
        ($($call:expr,)+) => { $( assert!($call.await.is_err()); )+ };
    }
    send!(
        pos.me(),
        pos.shops().list(),
        pos.shops().get(id),
        pos.shops().update(id, ShopUpdate::new(1000)),
        pos.products().list(Default::default()),
        pos.products().get(id),
        pos.products().create(ProductCreate::new("s", "Çaý", 2500)),
        pos.products().update(id, ProductUpdate::default()),
        pos.products().delete(id),
        pos.products().photo(id),
        pos.products().set_photo(id, [1], "image/png"),
        pos.product_groups().list(Default::default()),
        pos.product_groups().get(id),
        pos.product_groups().create(ProductGroupCreate::new(
            "s",
            "Köýnek",
            "Razmer",
            [VariantInput::new(1)]
        )),
        pos.product_groups()
            .update(id, ProductGroupUpdate::default()),
        pos.product_groups().delete(id),
        pos.product_groups().photo(id),
        pos.product_groups()
            .add_variants(id, VariantsAdd::new([VariantInput::new(1)])),
        pos.categories().list(Default::default()),
        pos.categories().get(id),
        pos.categories().create(CategoryCreate::new("s", "Içgiler")),
        pos.categories().update(id, CategoryUpdate::default()),
        pos.categories().delete(id),
        pos.customers().list(Default::default()),
        pos.customers().get(id),
        pos.customers().create(CustomerCreate::new("s", "Aman")),
        pos.customers().update(id, CustomerUpdate::default()),
        pos.customers().delete(id),
        pos.stock().list(Default::default()),
        pos.stock().get(id),
        pos.stock()
            .move_goods(StockMoveCreate::new("s", "p", 1000, StockMoveReason::Found)),
        pos.sales().list(Default::default()),
        pos.sales().get(id),
        pos.refunds().list(Default::default()),
        pos.refunds().get(id),
        pos.orders().list(Default::default()),
        pos.orders().get(id),
        pos.orders().create(OrderCreate::new(
            "s",
            "7",
            [OrderLineCreate::new("p", 1000)]
        )),
        pos.orders().cancel(id, OrderCancel::new("Gerek däl")),
        pos.changes().list(Default::default()),
        pos.commands().list(Default::default()),
        pos.commands().get(id),
        pos.links().list(Default::default()),
        pos.links()
            .put(LinkPut::new(LinkResource::Product, "7", "s", "p")),
        pos.links().delete(LinkResource::Product, id, "s"),
        pos.webhooks().list(),
        pos.webhooks().get(id),
        pos.webhooks()
            .create(WebhookCreate::new("https://example.com")),
        pos.webhooks().update(id, WebhookUpdate::default()),
        pos.webhooks().delete(id),
        pos.webhooks().test(id),
        pos.webhooks().deliveries(id, Some(5)),
        pos.sandbox().till(),
        pos.sandbox()
            .set_till(SandboxTill::new(true, SandboxOrders::Accept)),
        pos.sandbox().sale(SandboxSaleCreate::new(
            "s",
            [SandboxSaleLine::new("p", 1000)]
        )),
        pos.sandbox().reset(),
    );
    let called: BTreeSet<String> = server
        .seen()
        .into_iter()
        .map(|seen| {
            let path = seen.target.split('?').next().unwrap_or_default().to_owned();
            format!("{} {path}", seen.method)
        })
        .collect();
    let mut wanted = BTreeSet::new();
    for (path, operations) in spec()["paths"].as_object().unwrap() {
        let path = path
            .replace("{resource}", "product")
            .split('/')
            .map(|part| if part.starts_with('{') { "a%2Fb" } else { part })
            .collect::<Vec<_>>()
            .join("/");
        for (method, operation) in operations.as_object().unwrap() {
            if operation["operationId"].is_string() {
                wanted.insert(format!("{} {path}", method.to_uppercase()));
            }
        }
    }
    assert_eq!(called, wanted);
}
