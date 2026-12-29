// codechi:test rit
//! Selected search routing, not the legacy direct resolver. Registered foreign
//! estates remain unavailable without federation admission.
use crate::test_support;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use serde_json::json;
use std::collections::BTreeMap;
use test_support::SelectedV2Session;
fn search_args(estate: Option<&str>) -> BTreeMap<String, JsonValue> {
    let mut args = BTreeMap::from([("query".to_owned(), JsonValue::try_from(json!("anything")).unwrap())]);
    if let Some(estate) = estate { args.insert("estate_id".to_owned(), JsonValue::try_from(json!(estate)).unwrap()); }
    args
}
#[test]
fn selected_search_refuses_unknown_and_registered_foreign_estates() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let foreign = registry.register_inmemory("routing-test").to_string();
    let session = SelectedV2Session::new(registry);
    let mut failures = Vec::new();
    for (label, estate) in [("unknown", uuid::Uuid::new_v4().to_string()), ("registered foreign", foreign)] {
        let result = session.call("moot_memory_search", &search_args(Some(&estate))).expect("runner refusal");
        let expected = json!({
            "code":"invalid_argument", "message":"The requested estate is not available to this caller.", "retryable":false
        });
        if result["isError"] != true || result["structuredContent"]["error"] != expected {
            failures.push(format!("{label}: expected {expected}, actual {result}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn selected_search_malformed_estate_id_throws_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let error = session.call("moot_memory_search", &search_args(Some("not-a-uuid"))).expect_err("decoder rejects malformed UUID");
    assert_eq!(error.code, -32602);
}
#[test]
fn selected_search_accepts_default_and_implicit_estate() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let estate = session.default.estate_id.to_string();
    for args in [search_args(None), search_args(Some(&estate))] {
        let result = session.call("moot_memory_search", &args).expect("default estate admitted");
        assert_eq!(result["isError"], false, "{result}");
        assert_eq!(result["structuredContent"]["data"]["results"], json!([]));
    }
}
