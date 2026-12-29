// codechi:test zit
//! Precise and composed recall on a closed estate are `recall_unavailable`
//! refusals.

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::EstateRegistry;
use serde_json::json;

use super::support::{assert_recall_unavailable, call_tool};

/// Closes the registry's default estate. The registry keeps its handle, so
/// every later estate read through it fails.
fn close_default(registry: &EstateRegistry) {
    registry.default.coord.lock().expect("coordinator")
        .close(&registry.default.handle).expect("close disposable estate");
}

#[test]
fn precise_recall_on_a_closed_estate_is_recall_unavailable() {
    let registry = EstateRegistry::new_inmemory_bare();
    close_default(&registry);
    let dispatcher = Dispatcher::new(registry, "s197-precise", "test", "test", None);
    let response = call_tool(&dispatcher, "moot_recall_precise", json!({"query": "anything"}));
    assert_recall_unavailable(&response);
}

#[test]
fn composed_recall_on_a_closed_estate_is_recall_unavailable() {
    let registry = EstateRegistry::new_inmemory_bare();
    close_default(&registry);
    let dispatcher = Dispatcher::new(registry, "s197-composed", "test", "test", None);
    // The INTERFACE `moot_recall_composed` sample.
    let arguments = json!({
        "query": "what running shoes do I like now",
        "gather": [{"chain": {
            "anchor_memory_id": "0c000000-0000-4000-8000-000000000001",
            "kinds": ["parent"], "direction": "incoming", "depth": 1
        }}],
        "sequence": {"key": "event_time", "split": {"time_gap": 43200}, "unit_order": "last_time", "newest_first": true},
        "select": {
            "score": ["bm25", "span"], "aggregate": "max",
            "thresholds": [{"top_n": {"signal": "span", "n": 3}}],
            "revisions": true, "pick": "latest"
        },
        "limit": 1,
        "end_date": "2023-06-01"
    });
    let response = call_tool(&dispatcher, "moot_recall_composed", arguments);
    assert_recall_unavailable(&response);
}
