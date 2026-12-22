use hyzmat_ota::serde_json::json;
use hyzmat_ota::{
    AssetUpload, Distribution, HyzmatOta, Platform, PushKind, PushSendRequest, SigningKeyRequest,
    VersionPolicyRequest,
};
use hyzmat_test_support::{Answer, Server};

fn client(server: &Server, app: &str) -> HyzmatOta {
    HyzmatOta::builder()
        .api_key("secret-token")
        .base_url(server.url())
        .app(app)
        .build()
        .unwrap()
}

#[tokio::test]
async fn asks_for_the_app_once() {
    // An empty app counts as not set, so the client has to ask.
    let builds = json!({"builds": [], "policies": []});
    let server = Server::start(vec![
        Answer::json(
            200,
            json!({"name": "ci", "app": "shop", "scopes": ["publish"]}),
        ),
        Answer::json(200, builds.clone()),
        Answer::json(200, builds),
    ])
    .await;
    let ota = client(&server, "");
    ota.builds().list().await.unwrap();
    ota.clone().builds().list().await.unwrap();
    let targets: Vec<String> = server.seen().into_iter().map(|seen| seen.target).collect();
    assert_eq!(
        targets,
        [
            "/publish/whoami",
            "/publish/shop/builds",
            "/publish/shop/builds"
        ]
    );
}

#[tokio::test]
async fn an_account_token_needs_an_app() {
    let server = Server::start(vec![Answer::json(
        200,
        json!({"name": "ci", "app": null, "scopes": []}),
    )])
    .await;
    let error = client(&server, "").builds().list().await.unwrap_err();
    assert_eq!(error.code(), "app_required");
}

#[tokio::test]
async fn pushes_with_one_key_across_retries() {
    let busy = Answer::json(503, json!({})).header("retry-after", "0");
    let server = Server::start(vec![busy, Answer::json(200, json!({"campaignId": 7}))]).await;
    let push = PushSendRequest::new("shop", PushKind::Visible)
        .title("Salam")
        .ttl_s(60);
    let sent = client(&server, "shop").push().send(push).await.unwrap();
    assert_eq!(sent.campaign_id, 7);
    let seen = server.seen();
    assert_eq!(
        seen[0].headers["idempotency-key"],
        seen[1].headers["idempotency-key"]
    );
    assert_eq!(
        seen[0].text(),
        r#"{"app":"shop","kind":"visible","title":"Salam","ttlS":60}"#
    );
}

#[tokio::test]
async fn uploads_a_file() {
    let server = Server::start(vec![Answer::empty(201)]).await;
    let options = AssetUpload::default().ext(".png").content_type("image/png");
    client(&server, "shop")
        .assets()
        .upload("abc", vec![1, 2, 3], options)
        .await
        .unwrap();
    let seen = server.seen();
    assert_eq!(seen[0].method, "PUT");
    assert_eq!(
        seen[0].target,
        "/publish/assets/abc?ext=.png&type=image%2Fpng"
    );
    assert_eq!(seen[0].headers["content-type"], "application/octet-stream");
    assert_eq!(seen[0].body, [1, 2, 3]);
}

#[tokio::test]
async fn tells_keep_from_null() {
    let answer = || Answer::json(200, json!({"affected": 0}));
    let server = Server::start(vec![answer(), answer()]).await;
    let ota = client(&server, "shop");
    let keep = VersionPolicyRequest::new(Platform::Android, Distribution::Sideload);
    ota.versions().set_policy(keep.clone()).await.unwrap();
    ota.versions()
        .set_policy(keep.latest_build_id(None).preview(true))
        .await
        .unwrap();
    let seen = server.seen();
    assert_eq!(
        seen[0].text(),
        r#"{"platform":"android","distribution":"sideload"}"#
    );
    assert_eq!(
        seen[1].text(),
        r#"{"platform":"android","distribution":"sideload","latestBuildId":null}"#
    );
    assert_eq!(seen[1].target, "/publish/shop/version-policy?preview=1");
}

#[test]
fn never_shows_secrets() {
    let builder = HyzmatOta::builder().api_key("secret-token");
    let shown = format!("{builder:?} {:?}", builder.clone().build().unwrap());
    assert!(!shown.contains("secret-token"), "{shown}");
    let key = SigningKeyRequest::new("private", "public", "certificate");
    assert!(!format!("{key:?}").contains("private"));
}
