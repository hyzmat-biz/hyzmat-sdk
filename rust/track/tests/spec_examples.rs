//! Every answer and webhook example of `spec/track.json` decodes into the types of this crate.
//! Not part of the published package: the spec is outside the crate.

use std::time::{SystemTime, UNIX_EPOCH};

use hyzmat_test_support::sign;
use hyzmat_track::serde_json::{self, Value};
use hyzmat_track::*;
use serde::de::DeserializeOwned;

fn spec() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/track.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("spec/track.json")).unwrap()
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
            if id == "ingestEvents" {
                continue;
            }
            for (status, response) in operation["responses"].as_object().unwrap() {
                let example = &response["content"]["application/json"]["example"];
                if !status.starts_with('2') || example.is_null() {
                    continue;
                }
                match id {
                    "createEvents" => decode::<Accepted>(id, example),
                    "createRelease" => decode::<Release>(id, example),
                    "getStatsOverview" => decode::<Stats<Overview>>(id, example),
                    "getStatsActive" => decode::<Stats<Active>>(id, example),
                    "getStatsBreakdown" => decode::<Stats<Breakdown>>(id, example),
                    "getStatsProps" => decode::<Stats<PropStats>>(id, example),
                    "getStatsRetention" => decode::<Stats<Retention>>(id, example),
                    "getStatsVersions" => decode::<Stats<Versions>>(id, example),
                    "listStatsReleases" => decode::<Stats<ReleaseReport>>(id, example),
                    "getStatsInstalls" => decode::<Stats<Installs>>(id, example),
                    "getStatsHours" => decode::<Stats<Hours>>(id, example),
                    "getStatsOnline" => decode::<Stats<Online>>(id, example),
                    "listMonitors" => decode::<Vec<Monitor>>(id, &example["data"]),
                    "createMonitor" | "getMonitor" | "updateMonitor" => {
                        decode::<MonitorDetail>(id, example);
                    }
                    "listMonitorChecks" => decode::<Checks>(id, example),
                    "listMonitorIncidents" => decode::<Vec<Incident>>(id, &example["data"]),
                    other => panic!("{other} has no type in this test"),
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 17, "only {checked} examples found");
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
