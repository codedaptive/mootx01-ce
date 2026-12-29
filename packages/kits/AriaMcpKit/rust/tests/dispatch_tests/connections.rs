// codechi:test rit
//! Tier 2 connections: link_memories, connection_search and connection_map.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::file_one_memory_v2;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// 5. Tier 2 — Connections
// ---------------------------------------------------------------------------

#[test]
fn link_memories_creates_tunnel() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let from_id = file_one_memory_v2(&session, "source memory for link", "alpha/hub");
    let to_id = file_one_memory_v2(&session, "target memory for link", "beta/spoke");

    let result = session.call(
        "moot_link_memories",
        &args![
            "from_id" => from_id.as_str(),
            "to_id" => to_id.as_str(),
            "relationship" => "elaborates"
        ],
    )
    .expect("link_memories must not throw");
    assert!(is_success(&result), "link_memories must succeed; got: {result:?}");
    // The reply carries the minted tunnel id and the defaulted lifecycle, never
    // the endpoints or kind the caller sent (R-370); the kind is read back.
    let tunnel_id = selected_data(&result)["tunnel_id"].as_str().expect("minted tunnel id").to_owned();
    assert_eq!(selected_data(&result), &serde_json::json!({"tunnel_id": tunnel_id, "lifecycle": "active"}));
    let search = session.call(
        "moot_connection_search",
        &args!["memory_id" => from_id.as_str(), "direction" => "outgoing"],
    )
    .expect("connection_search must not throw");
    let edges = selected_data(&search)["edges"].as_array().expect("edges array");
    assert_eq!(edges.len(), 1, "the link is stored: {search:?}");
    assert_eq!(edges[0]["tunnel_id"], tunnel_id);
    assert_eq!(edges[0]["kind"], "elaborates");
}

#[test]
fn link_memories_missing_from_id_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let err = session.call(
        "moot_link_memories",
        &args!["to_id" => "00000000-0000-0000-0000-000000000000", "relationship" => "elaborates"],
    )
    .expect_err("missing from_id must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn connection_search_returns_outgoing_tunnels() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let from_id = file_one_memory_v2(&session, "connection search source", "search/from");
    let to_id = file_one_memory_v2(&session, "connection search target", "search/to");

    session.call(
        "moot_link_memories",
        &args!["from_id" => from_id.as_str(), "to_id" => to_id.as_str(), "relationship" => "references"],
    )
    .expect("link must succeed");

    let result = session.call(
        "moot_connection_search",
        &args!["memory_id" => from_id.as_str(), "direction" => "outgoing"],
    )
    .expect("connection_search must not throw");
    assert!(is_success(&result));
    let edges = selected_data(&result)["edges"].as_array().expect("edges array");
    assert_eq!(edges.len(), 1, "should find one outgoing connection");
    assert_eq!(edges[0]["to_id"], to_id);
}

#[test]
fn connection_map_returns_incoming_tunnels() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let from_id = file_one_memory_v2(&session, "connection map source", "map/from");
    let to_id = file_one_memory_v2(&session, "connection map target", "map/to");

    session.call(
        "moot_link_memories",
        &args!["from_id" => from_id.as_str(), "to_id" => to_id.as_str(), "relationship" => "validates"],
    )
    .expect("link must succeed");

    let result = session.call(
        "moot_connection_map",
        &args!["memory_id" => to_id.as_str()],
    )
    .expect("connection_map must not throw");
    assert!(is_success(&result));
    let edges = selected_data(&result)["edges"].as_array().expect("edges array");
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0]["from_id"], from_id);
}
