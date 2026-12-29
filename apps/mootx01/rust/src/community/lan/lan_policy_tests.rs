// codechi:test rit
use super::*;
use serde_json::{json, Value};

#[test]
fn policy_json_matches_fixture() {
    let result = LanPolicy { eligible_count: 3, ineligible_count: 7, policy_description: "Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served.".into() }.to_json();
    assert_eq!(result, json!({"eligibleCount":3, "ineligibleCount":7, "policyDescription":"Only explicitly LAN-eligible and export-eligible records below restricted sensitivity are served."}));
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/lan.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "lan-policy-mixed-eligibility").unwrap();
    assert_eq!(result, case["result"]);
}
