// codechi:test zit
//! The surface-selection test that runs on a real estate with its background encode drain,
//! moved from tests/surface_selection_tests.rs.

use std::sync::Arc;

use aria_mcp::estate_posture::EstatePosture;

use crate::dispatch_support::{tool_list, v2_dispatcher, MonitoringProbe};

#[path = "../contradictions_support.rs"]
mod contradictions_support;
use contradictions_support::call;

#[test]
fn v2_memory_mutations_are_selected_writes_before_legacy_dispatch() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let filed = call(&dispatcher, "moot_file_memory", serde_json::json!({
        "content":"typed mutation target", "subject":"typed mutation target", "location":"v2 mutation"
    }));
    let memory_id = filed["result"]["structuredContent"]["data"]["memory_id"]
        .as_str().expect("typed memory id");
    let updated = call(&dispatcher, "moot_update_memory", serde_json::json!({
        "memory_id": memory_id, "mutation": "confirm"
    }));
    assert_eq!(updated["result"]["isError"], false, "{updated}");
    assert_eq!(updated["result"]["structuredContent"]["tool"], "moot_update_memory");
    assert_eq!(updated["result"]["structuredContent"]["meta"]["effect"], "write");
    // An update names nothing the server chose, so its data is empty.
    assert_eq!(updated["result"]["structuredContent"]["data"], serde_json::json!({}));
    assert_eq!(updated["result"]["content"][0]["text"], "Updated memory.");

    let tools = tool_list(&dispatcher);
    let listed: std::collections::BTreeSet<&str> = tools["result"]["tools"]
        .as_array().expect("tools/list entries")
        .iter().map(|tool| tool["name"].as_str().expect("tool name")).collect();
    for name in [
        "moot_update_memory", "moot_withdraw_memory", "moot_erase_memory", "moot_confirm_memory",
        "moot_move_memory", "moot_link_memories", "moot_review_tunnel",
    ] {
        assert!(listed.contains(name), "selected catalog omitted {name}");
    }

    let erase = tools["result"]["tools"].as_array().expect("tools/list entries").iter()
        .find(|tool| tool["name"] == "moot_erase_memory").expect("erase-memory descriptor");
    assert_eq!(erase["inputSchema"]["properties"]["confirmation"]["type"], "boolean");
    assert_eq!(erase["inputSchema"]["properties"]["confirmation"]["const"], true);
    assert_eq!(erase["inputSchema"]["properties"]["reason"]["type"], "string");
    assert_eq!(erase["inputSchema"]["required"], serde_json::json!(["memory_id", "confirmation"]));

    let frozen = v2_dispatcher(Arc::new(MonitoringProbe::enabled())).with_posture(EstatePosture::Frozen);
    let refused = call(&frozen, "moot_confirm_memory", serde_json::json!({
        "memory_id": memory_id
    }));
    assert_eq!(refused["result"]["structuredContent"]["error"]["code"], "estate_frozen");
}
