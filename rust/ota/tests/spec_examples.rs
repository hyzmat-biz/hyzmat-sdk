//! Every answer example of `spec/ota.json` decodes into the types of this crate.
//! Not part of the published package: the spec is outside the crate.

use hyzmat_ota::serde_json::{self, Value};
use hyzmat_ota::*;
use serde::de::DeserializeOwned;

fn spec() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/ota.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("spec/ota.json")).unwrap()
}

fn decode<T: DeserializeOwned>(operation: &str, example: &Value) {
    if let Err(error) = serde_json::from_value::<T>(example.clone()) {
        panic!("{operation}: {error}");
    }
}

#[test]
fn decodes_every_answer_example() {
    let skipped = [
        "getManifest",
        "getAsset",
        "downloadBuild",
        "verifyTesterInvite",
        "sendDeviceEvents",
        "registerPushToken",
        "openDeviceSocket",
    ];
    let spec = spec();
    let mut checked = 0;
    for path in spec["paths"].as_object().unwrap().values() {
        for operation in path.as_object().unwrap().values() {
            let Some(id) = operation["operationId"].as_str() else {
                continue;
            };
            if skipped.contains(&id) {
                continue;
            }
            for (status, response) in operation["responses"].as_object().unwrap() {
                let example = &response["content"]["application/json"]["example"];
                if !status.starts_with('2') || example.is_null() {
                    continue;
                }
                match id {
                    "getTokenInfo" => decode::<TokenInfo>(id, example),
                    "checkAssets" => decode::<AssetCheckResult>(id, example),
                    "listUpdates" => decode::<Vec<UpdateRow>>(id, example),
                    "publishUpdate" | "promoteUpdate" | "rollbackUpdate" => {
                        decode::<CreatedGroup>(id, example);
                    }
                    "setRollout" => decode::<RolloutResult>(id, example),
                    "haltUpdate" => decode::<HaltResult>(id, example),
                    "setSigningKey" => decode::<SigningKeyResult>(id, example),
                    "listBuilds" => decode::<BuildsPage>(id, example),
                    "addBuild" => decode::<Build>(id, example),
                    "setVersionPolicy" => decode::<VersionPolicyResult>(id, example),
                    "sendPush" => decode::<PushSendResult>(id, example),
                    "getVersion" => decode::<VersionInfo>(id, example),
                    other => panic!("{other} has no type in this test"),
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 14, "only {checked} examples found");
}
