//! Runs a small web shop against the real server of Hyzmat POS on this computer. `HYZMAT_POS_SERVE` is
//! the folder with its `pos.json`, written by `TestServeTheSandbox` there. Without it nothing runs.

use std::time::Duration;

use hyzmat_pos::serde_json::{self, Value, json};
use hyzmat_pos::*;

/// A red picture of one pixel.
const PICTURE: [u8; 69] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x38, 0x21, 0x22, 0x02,
    0x00, 0x02, 0x98, 0x00, 0xf1, 0xa7, 0x4b, 0xa7, 0x10, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

async fn done(pos: &HyzmatPos, command: Command) -> Command {
    let now = pos.commands().wait_for(&command.id).await.unwrap();
    assert_eq!(now.status, CommandStatus::Done, "{:?}", now.problem);
    now
}

#[tokio::test]
#[allow(clippy::too_many_lines)]
async fn runs_a_small_web_shop() {
    let Ok(folder) = std::env::var("HYZMAT_POS_SERVE") else {
        return;
    };
    let config = std::fs::read(format!("{folder}/pos.json")).unwrap();
    let config: Value = serde_json::from_slice(&config).unwrap();
    let connect = |key: &str| {
        let url = config["url"].as_str().unwrap();
        HyzmatPos::builder().api_key(key).base_url(url).build()
    };
    let pos = connect(config["key"].as_str().unwrap()).unwrap();
    let run = hyzmat_core::idempotency_key()[..8].to_owned();
    let mark = format!("rs-{run}");

    let me = pos.me().await.unwrap();
    assert_eq!((me.mode, me.app.as_str()), (KeyMode::Test, "mi"));
    let shop = pos.shops().list().await.unwrap().remove(0).id;
    let on = SandboxTill::new(true, SandboxOrders::Accept);
    let off = SandboxTill::new(false, SandboxOrders::Accept);
    pos.sandbox().set_till(on.clone()).await.unwrap();
    let start = pos.changes().list(ListChanges::default()).await.unwrap();

    // A product, found again by our own id.
    let product = ProductCreate::new(&shop, format!("Çaý {run}"), 2500)
        .sku(&mark)
        .external_id(&mark);
    let id = done(&pos, pos.products().create(product).await.unwrap())
        .await
        .target
        .id;
    assert_eq!(pos.products().get(&id).await.unwrap().price_minor, 2500);
    let ours = ListLinks::default()
        .resource(LinkResource::Product)
        .external_id(&mark);
    let link = pos.links().iterate(ours).next().await.unwrap().unwrap();
    assert_eq!(link.id, id);

    // A price, and one that somebody else changed first.
    let price = |new: i64| {
        ProductUpdate::default()
            .price_minor(new)
            .expected("price_minor", 2500)
    };
    let command = pos.products().update(&id, price(2600)).await.unwrap();
    done(&pos, command).await;
    let command = pos.products().update(&id, price(2700)).await.unwrap();
    let late = pos.commands().wait_for(&command.id).await.unwrap();
    assert_eq!(late.status, CommandStatus::Rejected);
    assert_eq!(late.problem.unwrap().code, "catalog_edit_conflict");

    // Goods come in, one is ordered, more than there is cannot be.
    let found = StockMoveCreate::new(&shop, &id, 3000, StockMoveReason::Found);
    done(&pos, pos.stock().move_goods(found).await.unwrap()).await;
    let order = OrderCreate::new(&shop, &mark, [OrderLineCreate::new(&id, 1000)]);
    let order = done(&pos, pos.orders().create(order).await.unwrap()).await;
    let placed = pos.orders().get(&order.target.id).await.unwrap();
    assert_eq!(
        (placed.state, placed.total_minor),
        (OrderState::Accepted, 2600)
    );
    let stock = pos.stock().get(&id).await.unwrap();
    assert_eq!(
        json!([stock.on_hand_milli, stock.available_milli]),
        json!([3000, 2000])
    );
    let lines = [OrderLineCreate::new(&id, 9000)];
    let order_2 = OrderCreate::new(&shop, format!("{mark}-2"), lines);
    let error = pos.orders().create(order_2).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (409, "out_of_stock"));
    assert_eq!(error.body().unwrap()["items"][0]["available_milli"], 2000);
    let cancel = OrderCancel::new("Gerek däl");
    let command = pos.orders().cancel(&order.target.id, cancel).await.unwrap();
    done(&pos, command).await;

    // The till is off for a while.
    pos.sandbox().set_till(off).await.unwrap();
    let detail = ProductUpdate::default().detail("Täze");
    let command = pos.products().update(&id, detail).await.unwrap();
    let second = Duration::from_secs(1);
    let waiting = pos.commands().wait_for_up_to(&command.id, second).await;
    let waiting = waiting.unwrap();
    assert_eq!(waiting.status, CommandStatus::Waiting);
    pos.sandbox().set_till(on).await.unwrap();
    done(&pos, waiting).await;
    let clear = ProductUpdate::default().clear_detail();
    done(&pos, pos.products().update(&id, clear).await.unwrap()).await;
    assert_eq!(pos.products().get(&id).await.unwrap().detail, None);

    // A picture, and a sale at the till.
    let command = pos
        .products()
        .set_photo(&id, PICTURE, "image/png")
        .await
        .unwrap();
    done(&pos, command).await;
    assert!(pos.products().photo(&id).await.unwrap().len() > 100);
    let sale = SandboxSaleCreate::new(&shop, [SandboxSaleLine::new(&id, 1000)]);
    let sale = pos.sandbox().sale(sale).await.unwrap();
    assert_eq!(sale.total_minor, 2600);

    // Everything of it is in the changes, with who asked for it.
    let mut cursor = start.next_cursor;
    let mut events = Vec::new();
    loop {
        let params = ListChanges::default().cursor(&cursor).limit(2);
        let page = pos.changes().list(params).await.unwrap();
        for change in page.data {
            if change.id == id || change.id == sale.id {
                events.push((change.event, change.origin.map(|origin| origin.app)));
            }
        }
        cursor = page.next_cursor;
        if !page.has_more {
            break;
        }
    }
    assert!(events.contains(&("sale.created".to_owned(), None)));
    assert!(
        events
            .iter()
            .any(|(event, app)| event.starts_with("product.") && app.as_deref() == Some("mi"))
    );

    let mut all = pos.products().iterate(ListProducts::default().limit(1));
    let mut count = 0;
    while let Some(product) = all.next().await {
        product.unwrap();
        count += 1;
    }
    assert!(count >= 1);
    let error = connect("hzp_test_wrong").unwrap().me().await.unwrap_err();
    assert_eq!(error.status(), 401);
    let error = pos.products().get(&shop).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (404, "not_found"));
}
