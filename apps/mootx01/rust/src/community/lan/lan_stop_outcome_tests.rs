use super::*;
use serde_json::{json, Value};

#[test]
fn stopped_json() {
    let result = LanStopOutcome::Stopped.to_json();
    assert_eq!(result, json!({"outcome":"stopped"}));
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/lan.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "lan-stop-confirmed").unwrap();
    assert_eq!(result, case["result"]);
}

#[test]
fn failed_json() {
    assert_eq!(LanStopOutcome::Failed { reason: "unexpected-failure".into() }.to_json(), json!({"outcome":"failed", "reason":"unexpected-failure"}));
}
