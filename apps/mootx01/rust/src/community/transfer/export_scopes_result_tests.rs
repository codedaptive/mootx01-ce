// codechi:test rit
use super::*;
use crate::community::transfer::ExportScope;
use serde_json::Value;

#[test]
fn scopes_match_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-export-scopes-policy-owned").unwrap();
    let result = ExportScopesResult { scopes: vec![ExportScope { scope_token: "eligible-all".into(), candidate_count: 8, description: "All currently export-eligible records".into() }] }.to_json();
    assert_eq!(result["structuredContent"], case["result"]);
    assert_eq!(result["content"][0]["text"], "{\"scopes\":[{\"candidateCount\":8,\"description\":\"All currently export-eligible records\",\"scopeToken\":\"eligible-all\"}]}");
}
