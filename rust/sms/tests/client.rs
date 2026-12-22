use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hyzmat_sms::serde_json::{Value, json};
use hyzmat_sms::{
    DEFAULT_TOLERANCE, HyzmatSms, ListMessages, SendMessage, UpdateWebhook, WebhookEvent,
    verify_webhook,
};
use hyzmat_test_support::{Answer, Server, sign};

fn client(server: &Server) -> HyzmatSms {
    HyzmatSms::builder()
        .api_key("secret-key")
        .base_url(server.url())
        .build()
        .unwrap()
}

fn message(id: &str) -> Value {
    json!({
        "id": id, "project_id": 1, "device_id": null, "direction": "out", "to": "+99361234567",
        "from": null, "body": "Salam", "status": "teleported", "route": "pool", "segments": 1,
        "error": null, "sim_slot": null, "sim_number": null, "sms_at": null,
        "expires_at": "2026-12-23T09:30:00Z", "created_at": "2026-12-22T09:30:00Z",
        "updated_at": "2026-12-22T09:30:00Z", "added_later": true,
    })
}

#[tokio::test]
async fn sends_with_one_idempotency_key_across_retries() {
    let busy = Answer::json(503, json!({})).header("retry-after", "0");
    let server = Server::start(vec![busy, Answer::json(202, message("m1"))]).await;
    let sent = client(&server)
        .messages()
        .send(SendMessage::new("+99361234567", "Salam"))
        .await
        .unwrap();
    assert_eq!(sent.status.as_str(), "teleported");
    let seen = server.seen();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].target, "/messages");
    assert!(!seen[0].headers["idempotency-key"].is_empty());
    assert_eq!(
        seen[0].headers["idempotency-key"],
        seen[1].headers["idempotency-key"]
    );
    assert_eq!(seen[0].text(), r#"{"to":"+99361234567","body":"Salam"}"#);
}

#[tokio::test]
async fn walks_all_pages() {
    let server = Server::start(vec![
        Answer::json(
            200,
            json!({"messages": [message("a")], "next_before": "c1"}),
        ),
        Answer::json(
            200,
            json!({"messages": [message("b")], "next_before": null}),
        ),
    ])
    .await;
    let mut pager = client(&server)
        .messages()
        .iterate(ListMessages::default().limit(1));
    let mut ids = Vec::new();
    while let Some(message) = pager.next().await {
        ids.push(message.unwrap().id);
    }
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(server.seen()[1].target, "/messages?before=c1&limit=1");
}

#[tokio::test]
async fn reads_forward_until_nothing_is_new() {
    let server = Server::start(vec![
        Answer::json(
            200,
            json!({"messages": [message("a")], "next_before": null, "next_after": "a"}),
        ),
        Answer::json(
            200,
            json!({"messages": [], "next_before": null, "next_after": "a"}),
        ),
    ])
    .await;
    let mut pager = client(&server)
        .messages()
        .iterate(ListMessages::default().after(""));
    assert_eq!(pager.next().await.unwrap().unwrap().id, "a");
    assert!(pager.next().await.is_none());
    let targets: Vec<String> = server.seen().into_iter().map(|seen| seen.target).collect();
    assert_eq!(targets, ["/messages?after=", "/messages?after=a"]);
}

#[tokio::test]
async fn sends_only_what_was_set() {
    let webhook = json!({"id": 7, "url": "https://example.com", "events": [], "active": false,
        "created_at": "2026-12-22T09:00:00Z"});
    let server = Server::start(vec![Answer::json(200, webhook)]).await;
    let changes = UpdateWebhook::default().active(false);
    client(&server).webhooks().update(7, changes).await.unwrap();
    assert_eq!(server.seen()[0].text(), r#"{"active":false}"#);
}

#[test]
fn never_shows_the_key() {
    let builder = HyzmatSms::builder().api_key("secret-key");
    let shown = format!("{builder:?} {:?}", builder.clone().build().unwrap());
    assert!(!shown.contains("secret-key"), "{shown}");
}

#[test]
fn verifies_and_types_a_webhook() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let body = json!({"event": "message.received", "created_at": "2026-12-22T09:31:00Z",
        "data": message("in-1")})
    .to_string();
    let headers = [
        ("X-Hyzmat-Timestamp", now.to_string()),
        ("X-Hyzmat-Signature", sign("whsec_test", now, &body)),
    ];
    let event = verify_webhook(&body, &headers, "whsec_test", DEFAULT_TOLERANCE).unwrap();
    assert!(matches!(event, WebhookEvent::MessageReceived { data, .. } if data.id == "in-1"));

    let lookup = |name: &str| {
        headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    };
    verify_webhook(&body, &lookup, "whsec_test", Duration::from_secs(60)).unwrap();
    let error = verify_webhook(&body, &headers, "other", DEFAULT_TOLERANCE).unwrap_err();
    assert_eq!(error.code(), "invalid_signature");
}
