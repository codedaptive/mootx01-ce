// codechi:test rit
use serde_json::json;
use super::{list_lenses::run, super::call_test_support::with_call};

#[test]
fn provider_lens_list_contains_only_callable_provider_lenses() {
    with_call("moot_list_lenses", |call| {
        let result = run(call, json!({"verbose":true}).as_object().unwrap()).unwrap();
        let tools = result["structuredContent"]["data"]["tools"].as_array().unwrap();
        assert!(tools.iter().any(|tool| tool["name"] == "moot_lens_keystones"));
        assert!(!tools.iter().any(|tool| tool["name"] == "moot_dream"));
    });
}
