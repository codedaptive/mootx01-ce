// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serde_json::json;

use super::support::{call, data, file_api, get_full, is_success, link_api};

// ---------------------------------------------------------------------------
// A3 — TunnelKind wire strings must be camelCase in both wire paths.
// Debug formatting does not produce these strings (it gives Pascal case or
// flattened humps).
//
// Canonical wire set (Swift String(describing:)):
//   supersedes references blocks validates contradicts
//   derivesFrom covers elaborates respondsTo
//
// Tested on both paths:
//   1. moot_memory_get depth:full → estate_memory.rs → tunnels[].kind
//   2. moot_connection_search     → knowledge_journal.rs → edges[].kind
// ---------------------------------------------------------------------------

/// (relationship input, expected wire value)
const RELATIONSHIP_KINDS: &[(&str, &str)] = &[
    ("supersedes",   "supersedes"),
    ("references",   "references"),
    ("blocks",       "blocks"),
    ("validates",    "validates"),
    ("contradicts",  "contradicts"),
    ("derives_from", "derivesFrom"),
    ("covers",       "covers"),
    ("elaborates",   "elaborates"),
    ("responds_to",  "respondsTo"),
];

// slow: ten filings, nine links and nine full memory-get replies cover every relationship kind (6.743 s solo).
#[test]
fn tunnel_kind_wire_strings_in_memory_get_are_camelcase() {
    // Each spoke has one outgoing edge to a shared hub.
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let b = file_api(&dispatcher, "Shared tunnel-kind hub", None);
    for (relationship, expected) in RELATIONSHIP_KINDS {
        let a = file_api(&dispatcher, &format!("A-get-{}", relationship), None);
        link_api(&dispatcher, &a, &b, relationship);

        let mem = get_full(&dispatcher, &a);
        let tunnels = mem["tunnels"].as_array()
            .unwrap_or_else(|| panic!("tunnels key must be present for {}", relationship));
        assert_eq!(tunnels.len(), 1, "expected one tunnel for {}", relationship);
        let actual = tunnels[0]["kind"].as_str()
            .unwrap_or_else(|| panic!("kind must be string for {}", relationship));
        assert_eq!(
            actual, *expected,
            "memory_get tunnel kind for '{}' must be '{}' got '{}'",
            relationship, expected, actual
        );
    }
}

// slow: ten filings, nine links and nine outgoing searches cover every relationship kind (5.654 s solo).
#[test]
fn tunnel_kind_wire_strings_in_connection_search_are_camelcase() {
    // Each spoke has one outgoing edge to a shared hub.
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let b = file_api(&dispatcher, "Shared tunnel-kind hub", None);
    for (relationship, expected) in RELATIONSHIP_KINDS {
        let a = file_api(&dispatcher, &format!("A-cs-{}", relationship), None);
        link_api(&dispatcher, &a, &b, relationship);

        let result = call(&dispatcher, "moot_connection_search", json!({
            "memory_id": a, "direction": "outgoing", "limit": 10,
        }));
        assert!(is_success(&result), "connection_search must succeed for {}: {result}", relationship);
        let edges = data(&result)["edges"].as_array()
            .unwrap_or_else(|| panic!("edges must be present for {}", relationship));
        assert_eq!(edges.len(), 1, "expected one edge for {}", relationship);
        let actual = edges[0]["kind"].as_str()
            .unwrap_or_else(|| panic!("kind must be string in edge for {}", relationship));
        assert_eq!(
            actual, *expected,
            "connection_search edge kind for '{}' must be '{}' got '{}'",
            relationship, expected, actual
        );
    }
}
