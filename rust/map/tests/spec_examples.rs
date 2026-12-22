//! Every answer and webhook example of `spec/map.json` decodes into the types of this crate.
//! Not part of the published package: the spec is outside the crate.

use std::time::{SystemTime, UNIX_EPOCH};

use hyzmat_map::serde_json::{self, Value};
use hyzmat_map::*;
use hyzmat_test_support::sign;
use serde::de::DeserializeOwned;

fn spec() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/map.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("spec/map.json")).unwrap()
}

fn decode<T: DeserializeOwned>(operation: &str, example: &Value) {
    if let Err(error) = serde_json::from_value::<T>(example.clone()) {
        panic!("{operation}: {error}");
    }
}

fn check(id: &str, example: &Value) {
    match id {
        "ping" => decode::<Ping>(id, example),
        "getMapToken" => decode::<MapToken>(id, example),
        "geocode" | "autocomplete" | "listPopularPlaces" => decode::<SearchResults>(id, example),
        "reverseGeocode" => decode::<Reverse>(id, example),
        "listAdminAreas" => decode::<AreaList>(id, example),
        "getAdminGeometry" => decode::<Geometry>(id, example),
        "computeRoute" => decode::<Route>(id, example),
        "getEta" => decode::<Eta>(id, example),
        "computeMatrix" => decode::<Matrix>(id, example),
        "snapPoints" => decode::<SnapResult>(id, example),
        "matchTrace" => decode::<MatchResult>(id, example),
        "computeIsochrone" => decode::<Isochrones>(id, example),
        "listLayers" => decode::<Vec<Layer>>(id, example),
        "createLayer" | "getLayer" | "updateLayer" => decode::<Layer>(id, example),
        "listFeatures" | "queryFeatures" => decode::<FeaturePage>(id, example),
        "createFeatures" => decode::<CreatedFeatures>(id, example),
        "getFeature" | "replaceFeature" | "updateFeature" => decode::<Feature>(id, example),
        "importFeatures" => decode::<Imported>(id, example),
        "exportFeatures" => decode::<FeatureCollection>(id, example),
        "listAssets" => decode::<Vec<Asset>>(id, example),
        "createAsset" | "getAsset" | "updateAsset" => decode::<Asset>(id, example),
        "createDeviceToken" => decode::<DeviceToken>(id, example),
        "createPairingCode" => decode::<PairingCode>(id, example),
        "getLastPosition" => decode::<Option<Position>>(id, example),
        "listLastPositions" => decode::<Vec<Position>>(id, example),
        "getPositionHistory" if example["features"].is_array() => {
            decode::<HistoryGeoJson>(id, example);
        }
        "getPositionHistory" => decode::<HistoryPolyline>(id, example),
        "listTrips" => decode::<TripPage>(id, example),
        "listEvents" => decode::<EventPage>(id, example),
        "listGeofences" => decode::<Vec<Geofence>>(id, example),
        "createGeofence" | "getGeofence" | "updateGeofence" => decode::<Geofence>(id, example),
        "listWebhooks" => decode::<Vec<Webhook>>(id, example),
        "createWebhook" | "updateWebhook" => decode::<Webhook>(id, example),
        "listWebhookDeliveries" => decode::<Vec<Delivery>>(id, example),
        "getUsage" => decode::<Usage>(id, example),
        "getProjectStats" => decode::<ProjectStats>(id, example),
        "createViewerToken" => decode::<ViewerToken>(id, example),
        other => panic!("{other} has no type in this test"),
    }
}

#[test]
fn decodes_every_answer_example() {
    let skipped = [
        "getHealth",
        "getReady",
        "pairDevice",
        "uploadPositions",
        "connectDevice",
        "connectLive",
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
                let Some(content) = response["content"].as_object() else {
                    continue;
                };
                for (content_type, body) in content {
                    let example = &body["example"];
                    if !status.starts_with('2') || !content_type.contains("json") {
                        continue;
                    }
                    if body.get("example").is_some() {
                        check(id, example);
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked >= 45, "only {checked} examples found");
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
