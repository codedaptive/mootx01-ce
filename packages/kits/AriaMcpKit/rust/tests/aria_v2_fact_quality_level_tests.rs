// codechi:test rit
//! The two fact quality level tools through the live v2 dispatcher.
//! `moot_fact_quality_level_status` takes no argument and lists every fact kind
//! with its level (90 when unset) and origin; a frozen serve answers it.
//! `moot_fact_quality_level_set` takes a kind and a level, writes the estate's
//! `fact_extraction.level.<kind>` row and reports it read back; an unknown kind
//! or level is an invalid argument and writes nothing; a frozen serve refuses
//! it.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_posture::EstatePosture,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;
use genius_locus_kit::estate_preference_table::{EstatePreferenceTable, FactQualityLevelSetting};
use serde_json::json;

fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

fn dispatcher(registry: EstateRegistry) -> Dispatcher {
    Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None)
}

fn table(registry: &EstateRegistry) -> EstatePreferenceTable {
    registry.coord.lock().unwrap().preference_table(&registry.default.handle).unwrap()
}

fn levels(response: &serde_json::Value) -> Vec<serde_json::Value> {
    response["result"]["structuredContent"]["data"]["levels"].as_array().cloned().unwrap_or_default()
}

fn text(response: &serde_json::Value) -> String {
    response["result"]["content"][0]["text"].as_str().unwrap_or_default().to_string()
}

fn row(kind: &str, level: &str, origin: &str) -> serde_json::Value {
    json!({"kind": kind, "level": level, "origin": origin})
}

#[test]
fn status_lists_every_kind_at_90_and_set_writes_one_kind_read_back() {
    let registry = EstateRegistry::new_inmemory();
    let live = dispatcher(registry.clone());
    let shown = call(&live, "moot_fact_quality_level_status", json!({}));
    assert_eq!(levels(&shown), FactQualityLevelSetting::KINDS.iter().map(|k| row(k, "90", "default")).collect::<Vec<_>>());
    assert!(text(&shown).starts_with("Every fact kind is at 90 (default)."), "{}", text(&shown));

    let set = call(&live, "moot_fact_quality_level_set", json!({"kind": "age", "level": "80"}));
    assert_eq!(set["result"]["structuredContent"]["data"], json!({"origin": "setting"}));
    assert_eq!(text(&set), "Fact quality level saved (setting). A level takes effect when the server next builds its fact extractor (at its start, or when fact extraction is turned on).");
    assert_eq!(table(&registry).quality_level_rows().unwrap(),
        std::collections::BTreeMap::from([("age".to_string(), "80".to_string())]));

    let after = call(&live, "moot_fact_quality_level_status", json!({}));
    assert_eq!(levels(&after)[0], row("age", "80", "setting"));
    assert!(levels(&after)[1..].iter().all(|r| r["origin"] == "default"));
    assert!(text(&after).starts_with("Every fact kind is at 90 (default) except: age 80."), "{}", text(&after));
}

#[test]
fn bad_arguments_are_invalid_arguments_and_write_nothing() {
    let registry = EstateRegistry::new_inmemory();
    let live = dispatcher(registry.clone());
    for (arguments, path) in [
        (json!({"kind": "not_a_kind", "level": "90"}), "$.kind"),
        (json!({"kind": "age", "level": "70"}), "$.level"),
        (json!({"kind": "age", "level": 90}), "$.level"),
        (json!({"kind": "age"}), "$.level"),
        (json!({"kind": "age", "level": "90", "extra": true}), "$.extra"),
    ] {
        let refused = call(&live, "moot_fact_quality_level_set", arguments.clone());
        assert_eq!(refused["error"]["code"], -32602, "{arguments}");
        assert_eq!(refused["error"]["data"]["path"], path, "{arguments}");
    }
    let refused = call(&live, "moot_fact_quality_level_status", json!({"kind": "age"}));
    assert_eq!(refused["error"]["message"], "moot_fact_quality_level_status is inspection-only in ARIA v2 and accepts no arguments");
    assert!(table(&registry).quality_level_rows().unwrap().is_empty());
}

#[test]
fn a_frozen_serve_answers_the_status_tool_and_refuses_the_set_tool() {
    let registry = EstateRegistry::new_inmemory();
    let frozen = dispatcher(registry.clone()).with_posture(EstatePosture::Frozen);
    assert_eq!(levels(&call(&frozen, "moot_fact_quality_level_status", json!({}))).len(), FactQualityLevelSetting::KINDS.len());
    let refused = call(&frozen, "moot_fact_quality_level_set", json!({"kind": "age", "level": "80"}));
    assert_eq!(refused["result"]["structuredContent"]["error"]["code"], "estate_frozen");
    assert!(table(&registry).quality_level_rows().unwrap().is_empty());
}
