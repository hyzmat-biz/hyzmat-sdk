use hyzmat_test_support::{Answer, Server};
use hyzmat_track::serde_json::{Value, json};
use hyzmat_track::{
    BreakdownParams, Dimension, HyzmatTrack, ListIncidents, MonitorChanges, RangePreset,
    ServerEvent,
};

fn client(server: &Server) -> HyzmatTrack {
    HyzmatTrack::builder()
        .api_key("secret-key")
        .base_url(server.url())
        .build()
        .unwrap()
}

#[tokio::test]
async fn wraps_one_event_and_a_list() {
    let answer = |count: i64| Answer::json(202, json!({ "accepted": count }));
    let server = Server::start(vec![answer(1), answer(2)]).await;
    let track = client(&server);
    let one = ServerEvent::new("paid").prop("amount", 5);
    track.events().send(one).await.unwrap();
    let two = vec![ServerEvent::new("a"), ServerEvent::new("b")];
    assert_eq!(track.events().send(two).await.unwrap().accepted, 2);
    let seen = server.seen();
    assert_eq!(seen[0].target, "/events");
    assert_eq!(
        seen[0].text(),
        r#"{"events":[{"name":"paid","props":{"amount":5}}]}"#
    );
    assert_eq!(seen[1].text(), r#"{"events":[{"name":"a"},{"name":"b"}]}"#);
}

#[tokio::test]
async fn does_not_repeat_events() {
    let server = Server::start(vec![Answer::json(503, json!({"error": "unavailable"}))]).await;
    let error = client(&server)
        .events()
        .send(ServerEvent::new("paid"))
        .await
        .unwrap_err();
    assert_eq!(error.status(), 503);
    assert_eq!(server.seen().len(), 1);
}

#[tokio::test]
async fn writes_the_filters() {
    let server = Server::start(vec![Answer::json(400, json!({"code": "invalid_query"}))]).await;
    let params = BreakdownParams::new(Dimension::Page)
        .range(RangePreset::Last7Days)
        .country("TM");
    let error = client(&server).stats().breakdown(params).await.unwrap_err();
    assert_eq!(error.code(), "invalid_query");
    assert_eq!(
        server.seen()[0].target,
        "/stats/breakdown?country=TM&dim=page&range=7d"
    );
}

#[tokio::test]
async fn unwraps_lists() {
    let server = Server::start(vec![Answer::json(200, json!({"data": []}))]).await;
    let incidents = client(&server)
        .monitors()
        .incidents("m1", ListIncidents::default().limit(5))
        .await
        .unwrap();
    assert!(incidents.is_empty());
    assert_eq!(server.seen()[0].target, "/monitors/m1/incidents?limit=5");
}

#[tokio::test]
async fn tells_keep_from_null() {
    let server = Server::start(vec![Answer::json(404, json!({"code": "not_found"}))]).await;
    let changes = MonitorChanges::default().paused(true).keyword(None);
    let _ = client(&server).monitors().update("m1", changes).await;
    let body: Value = hyzmat_track::serde_json::from_slice(&server.seen()[0].body).unwrap();
    assert_eq!(body, json!({"keyword": null, "paused": true}));
}

#[test]
fn never_shows_the_key() {
    let builder = HyzmatTrack::builder().api_key("secret-key");
    let shown = format!("{builder:?} {:?}", builder.clone().build().unwrap());
    assert!(!shown.contains("secret-key"), "{shown}");
}
