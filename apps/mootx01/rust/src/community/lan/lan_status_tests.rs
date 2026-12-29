// codechi:test rit
use super::*;
use crate::community::lan::LanAuthentication;
use serde_json::{json, Value};

fn fixture(id: &str) -> Value {
    let data: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/lan.json"))).unwrap();
    data["cases"].as_array().unwrap().iter().find(|case| case["id"] == id).unwrap()["result"].clone()
}

#[test]
fn stopped_json() {
    let result = LanStatus::Stopped.to_json();
    assert_eq!(result, json!({"state":"stopped"}));
    assert_eq!(result, fixture("lan-default-off"));
}

#[test]
fn starting_json() {
    assert_eq!(LanStatus::Starting.to_json(), json!({"state":"starting"}));
}

#[test]
fn active_json() {
    let result = LanStatus::Active { endpoint: "http://192.168.1.10:4243".into(), authentication: LanAuthentication::Expired }.to_json();
    assert_eq!(result, json!({"state":"active", "endpoint":"http://192.168.1.10:4243", "authentication":"expired"}));
    assert_eq!(result, fixture("lan-expired-credential-visible"));
}

#[test]
fn interrupted_json() {
    let result = LanStatus::Interrupted { reason: "lan-network-unavailable".into() }.to_json();
    assert_eq!(result, json!({"state":"interrupted", "reason":"lan-network-unavailable"}));
    assert_eq!(result, fixture("lan-network-interrupted"));
}

#[test]
fn blocked_json() {
    assert_eq!(LanStatus::Blocked { reason: "lan-policy-forbidden".into() }.to_json(), json!({"state":"blocked", "reason":"lan-policy-forbidden"}));
}

#[test]
fn failed_json() {
    assert_eq!(LanStatus::Failed { reason: "unexpected-failure".into() }.to_json(), json!({"state":"failed", "reason":"unexpected-failure"}));
}
