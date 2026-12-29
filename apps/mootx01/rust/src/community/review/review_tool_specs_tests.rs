// codechi:test rit
//! review_tool_specs: the tool listing order through CommunityDispatch.

use crate::test_support::community::review::*;
use serde_json::json;

#[test]
fn b1_r16_six_review_tools_in_canonical_order() {
    let names: Vec<_> = dispatch().tool_specs().into_iter().map(|s| s.name).collect();
    assert_eq!(names, vec!["moot_community_contract_identity", "moot_community_estate_inspect", "moot_community_estate_create", "moot_community_estate_open", "moot_community_estate_migrate", "moot_community_estate_recover", "moot_community_estate_cancel", "moot_community_review_dashboard", "moot_community_review_session", "moot_community_review_apply", "moot_community_review_reverse", "moot_community_review_resolve_duplicate", "moot_community_review_complete"]);
}

#[test]
fn session_output_schema_lists_skipped_count() {
    let spec = dispatch().tool_specs().into_iter()
        .find(|s| s.name == "moot_community_review_session").unwrap();
    assert_eq!(spec.output_schema["properties"]["skippedCount"], json!({"type": "integer"}));
    assert_eq!(spec.output_schema["required"], json!(["outcome"]));
    assert!(spec.description.contains("A session result carries skippedCount: the number of records above the caller's unlock that the session hides, counted, never listed."));
}
