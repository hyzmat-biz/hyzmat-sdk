use hyzmat_map::serde_json::{Value, json};
use hyzmat_map::{
    GeocodeParams, HistoryFormat, HistoryParams, HyzmatMap, LatLon, ListFeatures, PositionHistory,
    ViewerTokenRequest,
};
use hyzmat_test_support::{Answer, Server};

fn client(server: &Server, project: &str) -> HyzmatMap {
    HyzmatMap::builder()
        .api_key("secret-key")
        .base_url(server.url())
        .project(project)
        .build()
        .unwrap()
}

#[tokio::test]
async fn asks_for_the_project_once() {
    // An empty project counts as not set, so the client has to ask.
    let server = Server::start(vec![
        Answer::json(200, json!({"kind": "sk", "project": "prj_1"})),
        Answer::json(200, json!([])),
        Answer::json(200, json!([])),
    ])
    .await;
    let map = client(&server, "");
    map.layers().list().await.unwrap();
    map.clone().geofences().list().await.unwrap();
    let targets: Vec<String> = server.seen().into_iter().map(|seen| seen.target).collect();
    assert_eq!(
        targets,
        [
            "/api/v1/ping",
            "/api/v1/projects/prj_1/layers",
            "/api/v1/projects/prj_1/geofences"
        ]
    );
}

#[tokio::test]
async fn a_key_without_a_project_says_so() {
    let server = Server::start(vec![Answer::json(
        200,
        json!({"kind": "sk", "project": null}),
    )])
    .await;
    let error = client(&server, "").layers().list().await.unwrap_err();
    assert_eq!(error.code(), "project_required");
}

#[tokio::test]
async fn writes_near_latitude_first() {
    let server = Server::start(vec![Answer::json(200, json!({"results": []}))]).await;
    let params = GeocodeParams::new("bazar").near(LatLon::new(37.9, 58.3));
    client(&server, "prj_1").geocode(params).await.unwrap();
    assert_eq!(
        server.seen()[0].target,
        "/api/v1/geocode?near=37.9%2C58.3&q=bazar"
    );
}

#[tokio::test]
async fn walks_all_feature_pages() {
    let feature = |id: &str| -> Value {
        json!({"type": "Feature", "id": id, "properties": {},
            "geometry": {"type": "Point", "coordinates": [58.3, 37.9]}})
    };
    let page = |id: &str, next: Value| {
        Answer::json(
            200,
            json!({"type": "FeatureCollection", "features": [feature(id)], "next": next}),
        )
    };
    let server = Server::start(vec![page("a", json!("c1")), page("b", Value::Null)]).await;
    let mut pager = client(&server, "prj_1")
        .features()
        .iterate("lyr_1", ListFeatures::default());
    let mut ids = Vec::new();
    while let Some(feature) = pager.next().await {
        ids.push(feature.unwrap().id);
    }
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(
        server.seen()[1].target,
        "/api/v1/projects/prj_1/layers/lyr_1/features?after=c1"
    );
}

#[tokio::test]
async fn returns_a_track_as_text() {
    let answer = Answer::new(200, "text/csv", "ts,lat,lon\n");
    let server = Server::start(vec![answer]).await;
    let params = HistoryParams::default().format(HistoryFormat::Csv);
    let history = client(&server, "prj_1")
        .positions()
        .history("ast_1", params)
        .await
        .unwrap();
    assert_eq!(history, PositionHistory::Csv("ts,lat,lon\n".into()));
    assert_eq!(
        server.seen()[0].target,
        "/api/v1/projects/prj_1/assets/ast_1/history?format=csv"
    );
}

#[tokio::test]
async fn no_position_is_none() {
    let server = Server::start(vec![Answer::json(200, Value::Null)]).await;
    let last = client(&server, "prj_1").positions().last("ast_1").await;
    assert!(last.unwrap().is_none());
}

#[tokio::test]
async fn sends_a_viewer_token_request() {
    let server = Server::start(vec![Answer::json(
        201,
        json!({"token": "t", "expires": 1, "project": "prj_1", "scope": "all"}),
    )])
    .await;
    client(&server, "prj_1")
        .viewer_tokens()
        .create(ViewerTokenRequest::all().ttl(60))
        .await
        .unwrap();
    assert_eq!(server.seen()[0].text(), r#"{"all":true,"ttl":60}"#);
}

#[test]
fn never_shows_the_key() {
    let builder = HyzmatMap::builder().api_key("secret-key");
    let shown = format!("{builder:?} {:?}", builder.clone().build().unwrap());
    assert!(!shown.contains("secret-key"), "{shown}");
}
