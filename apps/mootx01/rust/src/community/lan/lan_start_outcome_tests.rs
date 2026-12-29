// codechi:test rit
use super::*;
use crate::community::lan::LanAuthentication;
use serde_json::{json, Value};

fn fixture(id: &str) -> Value {
    let data: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/lan.json"))).unwrap();
    data["cases"].as_array().unwrap().iter().find(|case| case["id"] == id).unwrap()["result"].clone()
}

#[test]
fn started_json() {
    let result = LanStartOutcome::Started { endpoint: "http://192.168.1.10:4243".into(), authentication: LanAuthentication::Valid }.to_json();
    assert_eq!(result, json!({"outcome":"started", "endpoint":"http://192.168.1.10:4243", "authentication":"valid"}));
    assert_eq!(result, fixture("lan-start-confirmed"));
}

#[test]
fn denied_json() {
    let result = LanStartOutcome::Denied { reason: "lan-authority-missing".into() }.to_json();
    assert_eq!(result, json!({"outcome":"denied", "reason":"lan-authority-missing"}));
    assert_eq!(result, fixture("lan-start-refused-without-authority"));
}

#[test]
fn failed_json() {
    assert_eq!(LanStartOutcome::Failed { reason: "unexpected-failure".into() }.to_json(), json!({"outcome":"failed", "reason":"unexpected-failure"}));
}
