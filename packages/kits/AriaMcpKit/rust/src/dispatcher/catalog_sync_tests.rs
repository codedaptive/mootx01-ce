// codechi:test rit
//! Regression gate for the `retain`/`push` branches in
//! `with_memory_tool_enabled`.  This module reads the dispatcher's actual
//! `tools/list` response — the same bytes a client sees — not the inventory
//! or the surface catalog.
//!
//! It does NOT cover the `Dispatcher::new` env-var path: calling
//! `with_memory_tool_enabled` bypasses the env-var read, so commenting out
//! the append in `Dispatcher::new` leaves this test green.  The
//! production path is gated by
//! `tests/memory_tool_env_gate_tests.rs`, which constructs via
//! `Dispatcher::new` only and fails when that append is absent.

use crate::dispatcher::Dispatcher;
use crate::estate_registry::EstateRegistry;
use serving_lib::JSONRPCRequest;

/// Make a `tools/list` request against the dispatcher and return the array.
fn tools_list(dispatcher: &Dispatcher) -> Vec<serde_json::Value> {
    let raw = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}
    });
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(raw.clone()).unwrap()).expect("tools/list request must decode");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("tools/list response must serialize");
    response["result"]["tools"]
        .as_array()
        .expect("tools/list result must contain a `tools` array")
        .clone()
}

fn has_memory(tools: &[serde_json::Value]) -> bool {
    tools
        .iter()
        .any(|t| t.get("name").and_then(|n| n.as_str()) == Some("memory"))
}

/// Reads the dispatcher's actual tools/list response — not the inventory,
/// not the surface catalog — and asserts the `memory` entry is present when
/// enabled and absent when disabled.  The absolute counts (94 / 93) pin the
/// full roster so any addition or removal shows up here.
///
/// This pins the `retain`/`push` branches in `with_memory_tool_enabled`.
/// It does NOT cover the `Dispatcher::new` env-var append: see
/// `tests/memory_tool_env_gate_tests.rs` for that gate.
#[test]
fn dispatcher_catalog_includes_memory_tool_when_enabled_and_excludes_it_when_disabled() {
    let enabled = Dispatcher::new(
        EstateRegistry::new_inmemory(),
        "ARIA_MCP_Rust",
        "test",
        "test-serial",
        None,
    )
    .with_memory_tool_enabled(true);

    let disabled = Dispatcher::new(
        EstateRegistry::new_inmemory(),
        "ARIA_MCP_Rust",
        "test",
        "test-serial",
        None,
    )
    .with_memory_tool_enabled(false);

    let enabled_tools = tools_list(&enabled);
    let disabled_tools = tools_list(&disabled);

    // The `memory` entry is the sole difference between the two catalogs.
    assert_eq!(
        enabled_tools.len(),
        disabled_tools.len() + 1,
        "enabled tools/list must be exactly one entry longer than disabled; \
         enabled={}, disabled={}",
        enabled_tools.len(),
        disabled_tools.len(),
    );
    // Absolute counts pin the full roster: an unrelated addition or removal
    // will surface here before it can hide behind a relative-only assertion.
    assert_eq!(
        enabled_tools.len(),
        94,
        "enabled tools/list must have exactly 94 entries; got {}",
        enabled_tools.len(),
    );
    assert_eq!(
        disabled_tools.len(),
        93,
        "disabled tools/list must have exactly 93 entries; got {}",
        disabled_tools.len(),
    );
    assert!(
        has_memory(&enabled_tools),
        "enabled tools/list must contain a tool named `memory`",
    );
    assert!(
        !has_memory(&disabled_tools),
        "disabled tools/list must NOT contain a tool named `memory`",
    );
}
