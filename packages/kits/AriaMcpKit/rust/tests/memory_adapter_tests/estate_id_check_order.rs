// codechi:test rit
//! Port parity: estateID routing and the order of the argument checks.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JSONRPCRequest};
use uuid::Uuid;
use crate::test_support::SelectedV2Session;

use super::support::{
    assert_refused_with, invalid_argument_error, live_drawer_at, memory_call, session_with_memory,
};

/// A UUID the estate registry does not hold, in its hyphenated form.
fn unknown_estate_id() -> String {
    Uuid::new_v4().to_string()
}

// --- estateID and check order ---

#[test]
fn foreign_estate_id_is_refused_and_nothing_written() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let second = registry.register_inmemory("memory-tool-tests").to_string();
    let session = SelectedV2Session::new_with_memory_enabled(registry);
    let unknown = unknown_estate_id();
    let create_in = |estate: &str| {
        args! {"command" => "create", "path" => "/memories/f.txt", "file_text" => "foreign", "estateID" => estate}
    };
    // The shared resolver's error object passes through unchanged:
    // code -32602, its message, no data.
    let resolver_error = |message: String| JSONRPCError {
        code: JSONRPCErrorCode::INVALID_PARAMS,
        message,
        data: None,
    };
    assert_refused_with(
        memory_call(&session, &create_in(unknown.as_str())),
        resolver_error(format!("Unknown estateID: {unknown}")),
    );
    assert_refused_with(
        memory_call(&session, &create_in(second.as_str())),
        resolver_error(
            "Direct estateID routing is limited to the default estate; use moot_federated_recall for grant-authorized cross-estate reads."
                .to_string(),
        ),
    );
    assert!(live_drawer_at(&session, "/memories/f.txt").is_none(), "a refused create files nothing");
}

/// A foreign estateID on the memory tool is refused with the same JSON-RPC
/// error object another direct tool returns for the same estateID. The
/// comparator is the production-used shared-resolver export core. Selected
/// dataset admission has a different error contract.
#[test]
fn foreign_estate_id_error_matches_another_direct_tool() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let second = registry.register_inmemory("memory-tool-tests").to_string();
    // A clone shares the default estate, the registered estate and the
    // coordinator, so both tools resolve against the same estates.
    let comparator_registry = registry.clone();
    let session = SelectedV2Session::new_with_memory_enabled(registry);
    let unknown = unknown_estate_id();
    for estate in [unknown.as_str(), second.as_str()] {
        let memory_error = memory_call(
            &session,
            &args! {"command" => "create", "path" => "/memories/g.txt", "file_text" => "foreign", "estateID" => estate},
        )
        .expect_err("the memory tool refuses a foreign estateID");
        let comparator_error = aria_mcp::vault_tools::launch_export(
            &args! {"estateID" => estate},
            &comparator_registry,
            std::path::Path::new("unused-foreign-export"),
            vault_kit::VaultExportScope::default(),
            &aria_mcp::vault_tools::VaultJobLedger::new(),
        )
        .err().expect("direct export refuses a foreign estateID before opening the path");
        assert_eq!(memory_error, comparator_error, "the JSON-RPC error object for estateID {estate}");
    }
    assert!(live_drawer_at(&session, "/memories/g.txt").is_none(), "a refused create files nothing");
}

/// The direct-routing refusal names a tool, and that tool is in the catalog
/// `tools/list` serves on the same dispatcher.
#[test]
fn direct_routing_refusal_names_a_catalog_tool() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let second = registry.register_inmemory("memory-tool-tests").to_string();
    let session = SelectedV2Session::new_with_memory_enabled(registry);
    let error = memory_call(
        &session,
        &args! {"command" => "create", "path" => "/memories/r.txt", "file_text" => "routed", "estateID" => second.as_str()},
    )
    .expect_err("a direct tool with a foreign estateID is refused by the shared resolver");
    assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS, "the resolver refusal is -32602");
    let tail = error
        .message
        .split_once("use ")
        .map(|(_, tail)| tail)
        .unwrap_or_else(|| panic!("the refusal must name a tool after \"use \": {}", error.message));
    let named: String = tail
        .chars()
        .take_while(|c| c.is_ascii_lowercase() || *c == '_')
        .collect();
    assert!(
        named.starts_with("moot_") && named.len() > "moot_".len(),
        "the named tool must match moot_[a-z_]+; got {named:?} from: {}",
        error.message,
    );

    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/list",
        "params": {},
    })).unwrap())
    .expect("tools/list request must decode");
    let response = serde_json::from_slice::<serde_json::Value>(&session.dispatcher.handle(&request).encoded())
        .expect("tools/list response must serialize");
    let catalog: Vec<&str> = response["result"]["tools"]
        .as_array()
        .expect("tools/list result must carry a tools array")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(
        catalog.contains(&named.as_str()),
        "the refusal names {named}, which is not in the tools/list catalog; catalog: {catalog:?}",
    );
}

#[test]
fn bad_path_with_foreign_estate_id_answers_path_guard() {
    let session = session_with_memory();
    let unknown = unknown_estate_id();
    let outcome = memory_call(
        &session,
        &args! {"command" => "create", "path" => "/etc/x", "file_text" => "x", "estateID" => unknown.as_str()},
    );
    assert_refused_with(outcome, invalid_argument_error("path", "Path must start with /memories: /etc/x", None));
}

#[test]
fn wrong_typed_file_text_with_foreign_estate_id_answers_type_check() {
    let session = session_with_memory();
    let unknown = unknown_estate_id();
    let outcome = memory_call(
        &session,
        &args! {"command" => "create", "path" => "/memories/w.txt", "file_text" => 7, "estateID" => unknown.as_str()},
    );
    assert_refused_with(
        outcome,
        invalid_argument_error("file_text", "Argument 'file_text' must be a string.", Some("Provide file_text as a string.")),
    );
}

#[test]
fn rename_guards_old_path_before_new_path() {
    let session = session_with_memory();
    let outcome = memory_call(
        &session,
        &args! {"command" => "rename", "old_path" => "/etc/a", "new_path" => "/memories/../b"},
    );
    assert_refused_with(outcome, invalid_argument_error("old_path", "Path must start with /memories: /etc/a", None));
}
