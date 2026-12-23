use std::time::Duration;

use hyzmat_pos::serde_json::{Value, json};
use hyzmat_pos::{
    CommandStatus, HyzmatPos, ListProducts, ListStock, OrderCreate, OrderLineCreate, ProductUpdate,
};
use hyzmat_test_support::{Answer, Server};

fn client(server: &Server) -> HyzmatPos {
    HyzmatPos::builder()
        .api_key("secret-key")
        .base_url(server.url())
        .build()
        .unwrap()
}

fn command(status: &str) -> Answer {
    let spec: Value =
        serde_json::from_str(include_str!("../../../spec/pos.json")).expect("spec/pos.json");
    let answer = &spec["paths"]["/commands/{id}"]["get"]["responses"]["200"]["content"];
    let mut command = answer["application/json"]["example"].clone();
    command["status"] = json!(status);
    Answer::json(200, command)
}

#[tokio::test]
async fn makes_a_key_for_an_empty_one_and_refuses_one_that_cannot_be_sent() {
    let server = Server::start(vec![command("waiting")]).await;
    let pos = client(&server);
    let delete = async |key: &str| pos.products().idempotency_key(key).delete("p").await;
    delete(" ").await.unwrap();
    for key in ["sargyt-№7", &"k".repeat(129)] {
        assert_eq!(delete(key).await.unwrap_err().code(), "invalid_argument");
    }
    let seen = server.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].headers["idempotency-key"].len(), 36);
}

#[tokio::test]
async fn gives_every_write_its_own_key_or_yours() {
    let busy = Answer::json(503, json!({})).header("retry-after", "0");
    let server = Server::start(vec![busy, command("waiting")]).await;
    let pos = client(&server);
    pos.products().delete("p").await.unwrap();
    let changes = ProductUpdate::default()
        .price_minor(1)
        .clear_brand()
        .expected("price_minor", 2);
    pos.products().update("p", changes).await.unwrap();
    pos.products()
        .idempotency_key("photo-7")
        .set_photo("p", [0x89, 0x50], "image/png")
        .await
        .unwrap();
    let seen = server.seen();
    let key = |index: usize| seen[index].headers["idempotency-key"].as_str();
    assert_eq!(key(0), key(1));
    assert_ne!(key(1), key(2));
    assert_eq!(key(3), "photo-7");
    let sent: Value = serde_json::from_slice(&seen[2].body).unwrap();
    let expected = json!({"price_minor": 1, "brand": null, "expected": {"price_minor": 2}});
    assert_eq!(sent, expected);
    assert_eq!(seen[3].headers["content-type"], "image/png");
    assert_eq!(seen[3].body, [0x89, 0x50]);
}

#[tokio::test]
async fn walks_all_pages() {
    let link = |id: &str| json!({"resource": "product", "external_id": id, "shop_id": "s", "id": id, "created_at": "2026-12-22T09:30:00Z"});
    let server = Server::start(vec![
        Answer::json(
            200,
            json!({"data": [link("1"), link("2")], "next_cursor": "n"}),
        ),
        Answer::json(200, json!({"data": [link("3")], "next_cursor": null})),
    ])
    .await;
    let mut pager = client(&server).links().iterate(Default::default());
    let mut ids = Vec::new();
    while let Some(link) = pager.next().await {
        ids.push(link.unwrap().id);
    }
    assert_eq!(ids, ["1", "2", "3"]);
    let targets: Vec<_> = server.seen().into_iter().map(|seen| seen.target).collect();
    assert_eq!(targets, ["/links", "/links?cursor=n"]);
}

#[tokio::test]
async fn puts_every_param_into_the_address() {
    let page = Answer::json(200, json!({"data": [], "next_cursor": null}));
    let server = Server::start(vec![page]).await;
    let pos = client(&server);
    let params = ListProducts::default().shop_id("s").barcode("1 2").limit(3);
    pos.products().list(params).await.unwrap();
    let ids = ListStock::default().ids(["a", "b"]);
    pos.stock().list(ids).await.unwrap();
    let targets: Vec<_> = server.seen().into_iter().map(|seen| seen.target).collect();
    assert_eq!(
        targets,
        [
            "/products?barcode=1+2&limit=3&shop_id=s",
            "/stock?ids=a%2Cb"
        ]
    );
}

#[tokio::test]
async fn waits_for_the_till() {
    let server = Server::start(vec![command("waiting"), command("rejected")]).await;
    let pos = client(&server);
    let answer = pos
        .commands()
        .wait_for_up_to("c1", Duration::from_millis(21_500))
        .await
        .unwrap();
    assert_eq!(answer.status, CommandStatus::Rejected);
    let targets: Vec<_> = server.seen().into_iter().map(|seen| seen.target).collect();
    assert_eq!(targets, ["/commands/c1?wait=20", "/commands/c1?wait=20"]);
}

#[tokio::test]
async fn gives_the_waiting_command_back_when_the_time_is_over() {
    let server = Server::start(vec![command("waiting")]).await;
    let pos = client(&server);
    let answer = pos
        .commands()
        .wait_for_up_to("c1", Duration::from_millis(1200))
        .await
        .unwrap();
    assert_eq!(answer.status, CommandStatus::Waiting);
    let targets: Vec<_> = server.seen().into_iter().map(|seen| seen.target).collect();
    assert_eq!(
        targets,
        [
            "/commands/c1?wait=2",
            "/commands/c1?wait=1",
            "/commands/c1?wait=0"
        ]
    );
}

#[tokio::test]
async fn gives_the_picture_as_it_is_and_says_what_is_missing() {
    let missing = json!({"error": "too few", "code": "out_of_stock", "items": [{"product_id": "p", "available_milli": 0}]});
    let server = Server::start(vec![
        Answer::new(200, "image/jpeg", [0xff, 0xd8, 0x00]),
        Answer::json(409, &missing),
    ])
    .await;
    let pos = client(&server);
    assert_eq!(pos.products().photo("p").await.unwrap(), [0xff, 0xd8, 0x00]);
    let order = OrderCreate::new("s", "7", [OrderLineCreate::new("p", 1000)]);
    let error = pos.orders().create(order).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (409, "out_of_stock"));
    assert_eq!(error.body(), Some(&missing));
}

#[test]
fn never_shows_the_key() {
    let pos = HyzmatPos::new("top-secret").unwrap();
    assert!(!format!("{pos:?}").contains("top-secret"));
}
