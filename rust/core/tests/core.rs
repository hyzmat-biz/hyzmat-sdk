use std::time::{Duration, UNIX_EPOCH};

use hyzmat_core::serde_json::{self, Value, json};
use hyzmat_core::{Call, Core, HyzmatError, Options, ServiceConfig, segment, verify_webhook_at};
use hyzmat_test_support::{Answer, Server};

const CONFIG: ServiceConfig = ServiceConfig {
    service: "test",
    version: "1.2.3",
    base_url: "https://test.invalid",
    env: "HYZMAT_TEST_KEY_THAT_IS_NOT_SET",
};

fn options(base_url: &str) -> Options {
    Options {
        api_key: Some("secret-key".to_owned()),
        base_url: Some(base_url.to_owned()),
        ..Options::default()
    }
}

fn core(server: &Server) -> Core {
    Core::new(&CONFIG, options(server.url())).unwrap()
}

/// An answer that asks to try again at once.
fn busy(status: u16) -> Answer {
    Answer::json(status, json!({"error": "Busy", "code": "busy"})).header("retry-after", "0")
}

#[tokio::test]
async fn sends_the_key_the_agent_the_query_and_the_body() {
    let server = Server::start(vec![Answer::json(200, json!({"ok": true}))]).await;
    let call = Call::post("/things")
        .query(&json!({"a": 1, "list": ["x", "y"], "skip": null}))
        .unwrap()
        .json(&json!({"name": "Aý"}))
        .unwrap();
    let answer: Value = core(&server).json(call).await.unwrap();
    assert_eq!(answer, json!({"ok": true}));
    let seen = &server.seen()[0];
    assert_eq!(seen.method, "POST");
    assert_eq!(seen.target, "/things?a=1&list=x%2Cy");
    assert_eq!(seen.text(), r#"{"name":"Aý"}"#);
    assert_eq!(seen.headers["authorization"], "Bearer secret-key");
    assert_eq!(seen.headers["user-agent"], "hyzmat-test-rust/1.2.3");
    assert_eq!(seen.headers["content-type"], "application/json");
}

#[test]
fn says_which_variable_is_missing() {
    let error = Core::new(&CONFIG, Options::default()).unwrap_err();
    assert_eq!(error.code(), "missing_key");
    assert!(error.message().contains("HYZMAT_TEST_KEY_THAT_IS_NOT_SET"));
}

#[test]
fn refuses_a_key_that_cannot_be_sent_without_repeating_it() {
    for bad in ["two\nlines", "ключ", "key\u{7f}"] {
        let options = Options {
            api_key: Some(bad.into()),
            ..Options::default()
        };
        let error = Core::new(&CONFIG, options).unwrap_err();
        assert_eq!((error.status(), error.code()), (0, "invalid_key"));
        assert!(!error.message().contains(bad));
    }
}

#[tokio::test]
async fn turns_an_error_answer_into_an_error() {
    let body = json!({"error": "No such thing", "code": "not_found"});
    let server = Server::start(vec![Answer::json(404, body)]).await;
    let error = core(&server).empty(Call::get("/x")).await.unwrap_err();
    assert_eq!(
        (error.status(), error.code(), error.message()),
        (404, "not_found", "No such thing")
    );
}

#[tokio::test]
async fn survives_an_error_page_that_is_not_json() {
    let server = Server::start(vec![Answer::new(413, "text/html", "<html>")]).await;
    let error = core(&server).empty(Call::get("/x")).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (413, "http_413"));
}

#[tokio::test]
async fn accepts_204() {
    let server = Server::start(vec![Answer::empty(204)]).await;
    core(&server).empty(Call::delete("/x")).await.unwrap();
}

#[tokio::test]
async fn tries_a_safe_request_again() {
    let server = Server::start(vec![busy(429), busy(503), Answer::json(200, 1)]).await;
    let answer: u32 = core(&server).json(Call::get("/x")).await.unwrap();
    assert_eq!(answer, 1);
    assert_eq!(server.seen().len(), 3);
}

#[tokio::test]
async fn fails_at_once_when_the_wait_is_long() {
    let used_up = Answer::json(429, json!({"error": "Used up", "code": "quota_exceeded"}))
        .header("retry-after", "3600");
    let server = Server::start(vec![used_up]).await;
    let error = core(&server).empty(Call::get("/x")).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (429, "quota_exceeded"));
    assert_eq!(server.seen().len(), 1);
}

#[tokio::test]
async fn stops_after_max_retries() {
    let server = Server::start(vec![busy(503)]).await;
    let options = Options {
        max_retries: Some(1),
        ..options(server.url())
    };
    let core = Core::new(&CONFIG, options).unwrap();
    let error = core.empty(Call::get("/x")).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (503, "busy"));
    assert_eq!(server.seen().len(), 2);
}

#[tokio::test]
async fn never_repeats_an_unsafe_post() {
    let server = Server::start(vec![busy(503), Answer::json(200, 1)]).await;
    let call = Call::post("/x").json(&json!({})).unwrap();
    core(&server).empty(call).await.unwrap_err();
    assert_eq!(server.seen().len(), 1);
}

#[tokio::test]
async fn repeats_a_post_with_the_same_idempotency_key() {
    let server = Server::start(vec![busy(503), Answer::json(200, 1)]).await;
    let call = Call::post("/x")
        .json(&json!({}))
        .unwrap()
        .idempotency_key("k1");
    core(&server).empty(call).await.unwrap();
    let keys: Vec<String> = server
        .seen()
        .iter()
        .map(|seen| seen.headers["idempotency-key"].clone())
        .collect();
    assert_eq!(keys, ["k1", "k1"]);
}

#[tokio::test]
async fn gives_up_in_time() {
    let server = Server::start(vec![Answer::silence()]).await;
    let options = Options {
        timeout: Some(Duration::from_millis(50)),
        max_retries: Some(0),
        ..options(server.url())
    };
    let core = Core::new(&CONFIG, options).unwrap();
    let error = core.empty(Call::get("/x")).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (0, "timeout"));
}

#[tokio::test]
async fn reports_a_server_that_cannot_be_reached() {
    let options = Options {
        max_retries: Some(0),
        ..options("http://127.0.0.1:1")
    };
    let core = Core::new(&CONFIG, options).unwrap();
    let error = core.empty(Call::get("/x")).await.unwrap_err();
    assert_eq!((error.status(), error.code()), (0, "network"));
}

#[tokio::test]
async fn refuses_ids_that_would_reach_another_route() {
    let server = Server::start(vec![Answer::empty(204)]).await;
    for id in ["", ".", ".."] {
        let call = Call::delete(format!("/layers/{}", segment(id)));
        let error = core(&server).empty(call).await.unwrap_err();
        assert_eq!(error.code(), "invalid_argument");
    }
    assert!(server.seen().is_empty());
    assert_eq!(segment("a/b ?#"), "a%2Fb%20%3F%23");
}

#[tokio::test]
async fn never_shows_the_key() {
    let body = json!({"error": "Bad key", "code": "unauthorized"});
    let server = Server::start(vec![Answer::json(401, body)]).await;
    let core = core(&server);
    let error: HyzmatError = core.empty(Call::get("/x")).await.unwrap_err();
    let shown = format!("{core:?} {error:?} {error} {:?}", options(server.url()));
    assert!(!shown.contains("secret-key"), "{shown}");
}

#[test]
fn checks_the_webhook_vectors() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/webhook-vectors.json"
    );
    let file = std::fs::read_to_string(path).expect("spec/webhook-vectors.json");
    let file: Value = serde_json::from_str(&file).unwrap();
    let names = &file["header_names"];
    let vectors = file["vectors"].as_array().unwrap();
    assert!(!vectors.is_empty());
    for vector in vectors {
        let text = |name: &str| vector[name].as_str().unwrap();
        let headers = [
            (names["timestamp"].as_str().unwrap(), text("timestamp")),
            (names["signature"].as_str().unwrap(), text("signature")),
        ];
        let now = UNIX_EPOCH + Duration::from_secs(vector["now"].as_u64().unwrap());
        let result = verify_webhook_at(
            text("body").as_bytes(),
            &headers,
            text("secret"),
            hyzmat_core::DEFAULT_TOLERANCE,
            now,
        );
        let valid = vector["valid"].as_bool().unwrap();
        assert_eq!(result.is_ok(), valid, "{}", text("name"));
        if let Err(error) = result {
            assert_eq!(error.code(), "invalid_signature");
        }
    }
}

#[tokio::test]
async fn keeps_the_whole_error_and_gives_bytes_as_they_are() {
    let body = json!({"error": "Too few", "code": "out_of_stock", "items": [1]});
    let server = Server::start(vec![
        Answer::json(409, &body),
        Answer::new(502, "text/html", "<h1>Bad</h1>"),
        Answer::new(200, "image/png", [0xff, 0x00]),
    ])
    .await;
    let options = Options {
        max_retries: Some(0),
        ..options(server.url())
    };
    let core = Core::new(&CONFIG, options).unwrap();
    let error = core.json::<Value>(Call::get("/a")).await.unwrap_err();
    assert_eq!(error.body(), Some(&body));
    let error = core.json::<Value>(Call::get("/a")).await.unwrap_err();
    assert_eq!(error.body(), None);
    assert_eq!(core.bytes(Call::get("/a")).await.unwrap(), [0xff, 0x00]);
    assert_eq!(server.seen()[2].headers["accept"], "*/*");
}

#[tokio::test]
async fn a_call_can_have_its_own_time_limit() {
    let server = Server::start(vec![Answer::silence()]).await;
    let options = Options {
        max_retries: Some(0),
        ..options(server.url())
    };
    let call = Call::get("/slow").timeout(Duration::from_millis(50));
    let core = Core::new(&CONFIG, options).unwrap();
    let error = core.json::<Value>(call).await.unwrap_err();
    assert_eq!(error.code(), "timeout");
}
