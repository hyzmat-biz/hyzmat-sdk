//! Every answer and webhook example of `spec/sms.json` decodes into the types of this crate.
//! Not part of the published package: the spec is outside the crate.

use std::time::{SystemTime, UNIX_EPOCH};

use hyzmat_sms::serde_json::{self, Value};
use hyzmat_sms::{
    DEFAULT_TOLERANCE, Delivery, Device, Message, MessagePage, Queue, Stats, Webhook, WebhookEvent,
    verify_webhook,
};
use hyzmat_test_support::sign;
use serde::de::DeserializeOwned;

fn spec() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/sms.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("spec/sms.json")).unwrap()
}

fn decode<T: DeserializeOwned>(operation: &str, example: &Value) {
    if let Err(error) = serde_json::from_value::<T>(example.clone()) {
        panic!("{operation}: {error}");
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
            if id == "pairDevice" {
                continue;
            }
            for (status, response) in operation["responses"].as_object().unwrap() {
                let example = &response["content"]["application/json"]["example"];
                if !status.starts_with('2') || example.is_null() {
                    continue;
                }
                match id {
                    "listDevices" => decode::<Vec<Device>>(id, example),
                    "getDevice" => decode::<Device>(id, example),
                    "listMessages" => decode::<MessagePage>(id, example),
                    "sendMessage" | "getMessage" | "cancelMessage" | "retryMessage" => {
                        decode::<Message>(id, example);
                    }
                    "getQueue" => decode::<Queue>(id, example),
                    "getStats" => decode::<Stats>(id, example),
                    "listWebhooks" => decode::<Vec<Webhook>>(id, example),
                    "createWebhook" | "updateWebhook" => decode::<Webhook>(id, example),
                    "listWebhookDeliveries" => decode::<Vec<Delivery>>(id, example),
                    other => panic!("{other} has no type in this test"),
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 14, "only {checked} examples found");
}

#[test]
fn types_every_webhook_example() {
    let spec = spec();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for (name, webhook) in spec["webhooks"].as_object().unwrap() {
        let content = &webhook["post"]["requestBody"]["content"]["application/json"];
        let body = content["example"].to_string();
        let headers = [
            ("x-hyzmat-timestamp", now.to_string()),
            ("x-hyzmat-signature", sign("whsec_test", now, &body)),
        ];
        let event = verify_webhook(&body, &headers, "whsec_test", DEFAULT_TOLERANCE).unwrap();
        assert_eq!(event.event(), name);
        assert!(
            !matches!(event, WebhookEvent::Unknown { .. }),
            "{name}: {event:?}"
        );
    }
}
