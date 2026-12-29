// codechi:test rit
//! The refused set at a frozen dispatcher is the mutation inventory's refused set,
//! checked against the shared frozen refusal fixture and the catalog's annotations.

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateRegistry;
use serde_json::Value as JsonValue;

use super::support::{make_dispatcher, tools_call};

// ── Frozen refusal set == mutation inventory refused set ────────────────────
// The gate reads
// the inventory by tool name and never the typed effect. The catalog reads the
// same table: a refused tool is advertised `readOnlyHint: false` and typed
// `Write`, so a client that auto-approves read-only tools prompts for every
// listed tool (moot_hunt_contradictions, moot_migration_run and
// moot_vault_export included). The gate runs after decode, so each fixture
// call carries arguments that decode.

fn inventory_refused_set() -> std::collections::BTreeSet<String> {
    use aria_mcp::tool_mutation_inventory::{ADDITIVE_WRITE_TOOLS, DESTRUCTIVE_TOOLS, MUTATION_TOOLS};
    ADDITIVE_WRITE_TOOLS.iter().chain(MUTATION_TOOLS).chain(DESTRUCTIVE_TOOLS)
        .map(|tool| tool.to_string()).collect()
}

fn frozen_fixture_calls(key: &str) -> Vec<(String, JsonValue)> {
    let fixture: JsonValue = serde_json::from_str(include_str!(
        "../../../Tests/Conformance/aria_v2_frozen_refusal_calls.json"
    ))
    .expect("frozen refusal fixture must parse");
    fixture[key].as_array().expect("calls array").iter()
        .map(|call| (call["tool"].as_str().expect("tool").to_owned(), call["arguments"].clone()))
        .collect()
}

fn refusal_code(response: &JsonValue) -> &JsonValue {
    &response["result"]["structuredContent"]["error"]["code"]
}

#[test]
fn frozen_refusal_set_fixture_names_exactly_the_inventory_refused_set() {
    let calls = frozen_fixture_calls("calls");
    let tools: std::collections::BTreeSet<String> = calls.iter().map(|(tool, _)| tool.clone()).collect();
    assert_eq!(tools.len(), calls.len(), "fixture repeats a tool");
    assert_eq!(tools, inventory_refused_set());
}

#[test]
fn frozen_refusal_set_read_only_hint_follows_the_inventory() {
    use aria_mcp::v2::{catalog::{selected_registry_with_vault, selected_tools_for_registry},
                       operation::V2OperationEffect};
    use std::collections::BTreeSet;
    // Vault on, memory adapter off: the same catalog the fixture covers.
    let registry = selected_registry_with_vault(true);
    let tools = selected_tools_for_registry(&registry);
    let tools = tools.as_array().expect("tools array");
    let with_hint = |hint: bool| -> BTreeSet<String> {
        tools.iter().filter(|tool| tool["annotations"]["readOnlyHint"] == hint)
            .map(|tool| tool["name"].as_str().expect("name").to_owned()).collect()
    };
    let read_set: BTreeSet<String> = frozen_fixture_calls("read_calls").into_iter().map(|(tool, _)| tool).collect();
    let refused_set: BTreeSet<String> = frozen_fixture_calls("calls").into_iter().map(|(tool, _)| tool).collect();
    assert_eq!(with_hint(true), read_set, "readOnlyHint true set differs from the frozen read set");
    assert_eq!(with_hint(false), refused_set, "readOnlyHint false set differs from the refused set");
    assert_eq!(with_hint(true).len() + with_hint(false).len(), tools.len(), "a tool carries no boolean readOnlyHint");

    // The digest hashes the effect, not the annotations, so the effect must
    // agree with the inventory for the digest to move when the table does.
    let writes: BTreeSet<String> = registry.operations()
        .filter(|operation| operation.effect == V2OperationEffect::Write)
        .map(|operation| operation.public_name.clone()).collect();
    assert_eq!(writes, inventory_refused_set(), "write effect and refused set differ");

    // destructiveHint keeps its effect rule: true for the three
    // tools the inventory moved to write, though none deletes.
    for name in ["moot_vault_export", "moot_migration_run", "moot_hunt_contradictions"] {
        let tool = tools.iter().find(|tool| tool["name"] == name).expect("tool listed");
        assert_eq!(tool["annotations"]["destructiveHint"], true, "{name} destructiveHint");
    }
}

#[test]
fn frozen_refusal_set_refuses_every_inventory_tool() {
    let frozen = make_dispatcher(EstateRegistry::new_inmemory_bare(), EstatePosture::Frozen);
    for (tool, arguments) in frozen_fixture_calls("calls") {
        let response = tools_call(&frozen, &tool, arguments);
        assert!(response.get("error").is_none(), "{tool} fixture arguments must decode: {response}");
        assert_eq!(refusal_code(&response), "estate_frozen", "{tool} was answered on a frozen serve: {response}");
    }
}

#[test]
fn frozen_refusal_set_read_calls_name_exactly_the_frozen_read_set() {
    let calls = frozen_fixture_calls("read_calls");
    let tools: std::collections::BTreeSet<String> = calls.iter().map(|(tool, _)| tool.clone()).collect();
    assert_eq!(tools.len(), calls.len(), "fixture repeats a tool");
    let reads: std::collections::BTreeSet<String> =
        aria_mcp::tool_mutation_inventory::FROZEN_READ_TOOLS.iter().map(|tool| tool.to_string()).collect();
    assert_eq!(tools, reads);
}

// slow: 62 read-tool fixture calls exhaust the inventory through the frozen dispatcher (7.956 s solo).
#[test]
fn frozen_refusal_set_refuses_no_tool_outside_the_inventory() {
    // Every read tool, with arguments that decode, reaches the gate and is let
    // through. With the completeness test (every reachable tool is in exactly
    // one frozen set) this covers every tool outside the refused set except
    // command-classified `memory`, tested per command elsewhere.
    let frozen = make_dispatcher(EstateRegistry::new_inmemory_bare(), EstatePosture::Frozen);
    for (tool, arguments) in frozen_fixture_calls("read_calls") {
        let response = tools_call(&frozen, &tool, arguments);
        assert!(response.get("error").is_none(), "{tool} fixture arguments must decode: {response}");
        assert_ne!(refusal_code(&response), "estate_frozen", "{tool} is not in the inventory but was refused");
    }
}
