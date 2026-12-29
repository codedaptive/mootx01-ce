// codechi:test rit
use super::*;
use serde_json::Value;

#[test]
fn scope_matches_export_scopes_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-export-scopes-policy-owned").unwrap();
    let scope = ExportScope { scope_token: "eligible-all".into(), candidate_count: 8, description: "All currently export-eligible records".into() };
    assert_eq!(scope.to_json(), case["result"]["scopes"][0]);
}
