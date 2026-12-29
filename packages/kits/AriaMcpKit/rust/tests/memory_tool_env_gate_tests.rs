// codechi:test rit
//! Integration gate for the `MOOTX01_MEMORY_TOOL` production path.
//!
//! # What this gates
//!
//! `Dispatcher::new` reads `MOOTX01_MEMORY_TOOL` from the process environment
//! once at construction and appends the `memory` schema to `tools` when the
//! var equals `"1"`. That append is the production path every client sees.
//!
//! The lib-test `catalog_sync_tests::dispatcher_catalog_includes_memory_tool_when_enabled_and_excludes_it_when_disabled`
//! exercises the same counts and names, but it calls `with_memory_tool_enabled`
//! — a builder override that bypasses the env-var read in `Dispatcher::new`.
//! That test therefore PASSES even when the `Dispatcher::new` append is
//! deleted, leaving the production regression invisible.
//!
//! Each test re-executes itself in a fresh child before changing the environment.
//! Other modules construct dispatchers without taking a lock, so a writer-only
//! lock cannot keep them from reading the temporary `MOOTX01_MEMORY_TOOL` value.
//! The child runs only its selected test, with mutations before dispatcher use.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;

/// Issue `tools/list` through `dispatcher` and return the tools array.
///
/// Drives the same JSON-RPC wire path a real MCP client uses — not an
/// internal field read. The response is what the client sees.
fn tools_list(dispatcher: &Dispatcher) -> Vec<serde_json::Value> {
    let raw = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/list",
        "params": {}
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

/// Asserts that `Dispatcher::new` includes `memory` in `tools/list` when
/// `MOOTX01_MEMORY_TOOL=1` is set in the process environment.
///
/// The test calls `Dispatcher::new` directly — no `with_memory_tool_enabled`
/// call — so the only path that can put `memory` in the catalog is the
/// env-var read inside `Dispatcher::new`. If that append is removed, this
/// test fails; the lib-level `catalog_sync_tests` test continues to pass
/// because it uses the builder override. That contrast is the discrimination
/// this file exists to provide.
#[test]
fn memory_tool_present_when_env_var_enabled() {
    // MOOTX01_MEMORY_TOOL is read by every Dispatcher::new and inherited by children.
    if crate::reexec::run_in_child() {
        return;
    }

    // The exact-test child has no competing dispatcher/environment readers.
    std::env::set_var("MOOTX01_MEMORY_TOOL", "1");

    let dispatcher = Dispatcher::new(
        EstateRegistry::new_inmemory(),
        "ARIA_MCP_Rust",
        "test",
        "test-serial",
        None,
    );
    // Changing the environment after construction must not change this catalog.
    std::env::set_var("MOOTX01_MEMORY_TOOL", "0");

    let tools = tools_list(&dispatcher);

    assert_eq!(
        tools.len(),
        94,
        "MOOTX01_MEMORY_TOOL=1: tools/list must have 94 entries (the 93 selected tools plus `memory`); got {}",
        tools.len(),
    );
    assert!(
        has_memory(&tools),
        "MOOTX01_MEMORY_TOOL=1: tools/list must contain a tool named `memory`",
    );
    // The adapter carries no annotations, so the MCP defaults apply
    // (read-only false).
    let memory = tools.iter().find(|t| t["name"] == "memory").expect("memory listed");
    assert!(memory.get("annotations").is_none(), "memory annotations: {memory}");
}

/// Asserts that `Dispatcher::new` excludes `memory` from `tools/list` when
/// `MOOTX01_MEMORY_TOOL` is absent or `"0"`.
///
/// Same direct-construction discipline as the enabled test: no
/// `with_memory_tool_enabled` call. The fresh child cannot inherit another
/// test's enabled setting.
#[test]
fn memory_tool_absent_when_env_var_disabled() {
    // MOOTX01_MEMORY_TOOL is read by every Dispatcher::new and inherited by children.
    if crate::reexec::run_in_child() {
        return;
    }

    // Explicitly set to "0"; the default (absent) would also disable the
    // tool, but an explicit value makes the test intent unambiguous.
    // Safety: same rationale as the enabled test above.
    std::env::set_var("MOOTX01_MEMORY_TOOL", "0");

    let dispatcher = Dispatcher::new(
        EstateRegistry::new_inmemory(),
        "ARIA_MCP_Rust",
        "test",
        "test-serial",
        None,
    );

    let tools = tools_list(&dispatcher);

    assert_eq!(
        tools.len(),
        93,
        "MOOTX01_MEMORY_TOOL=0: tools/list must have 93 entries; got {}",
        tools.len(),
    );
    assert!(
        !has_memory(&tools),
        "MOOTX01_MEMORY_TOOL=0: tools/list must NOT contain a tool named `memory`",
    );
}
