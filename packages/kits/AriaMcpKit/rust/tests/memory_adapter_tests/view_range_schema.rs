// codechi:test rit
//! The advertised view_range schema and its cross-port conformance pin.

use aria_mcp::estate_registry::EstateRegistry;
use crate::test_support::SelectedV2Session;

// --- The advertised view_range schema ---

/// The memory tool's inputSchema as served by `tools/list` with the tool enabled.
fn served_memory_input_schema() -> serde_json::Value {
    use serving_lib::{JSONRPCRequest, ResponsePayload};
    let session = SelectedV2Session::new_with_memory_enabled(EstateRegistry::new_inmemory_bare());
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}
    })).unwrap()).expect("tools/list request must decode");
    let result = match session.dispatcher.handle(&request).payload {
        ResponsePayload::Result(r) => serving_lib::to_sj(r),
        ResponsePayload::Error(e) => panic!("tools/list failed: {e:?}"),
    };
    result["tools"].as_array().expect("tools array").iter()
        .find(|t| t["name"] == "memory").expect("memory tool listed")["inputSchema"].clone()
}

#[test]
fn view_range_schema_is_contract_object() {
    let schema = served_memory_input_schema();
    let contract = serde_json::json!({
        "type": ["string", "array"],
        "items": {"type": "integer"},
        "minItems": 2,
        "maxItems": 2,
        "description": "Optional line range for view: a 'start,end' string or a [start, end] integer pair. 1-based; end -1 means end of file."
    });
    assert_eq!(schema["properties"]["view_range"], contract);
}

/// Cross-port pin: Rust's memory inputSchema equals the one the Swift port
/// records in the conformance fixture.
#[test]
fn memory_input_schema_matches_conformance_fixture() {
    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("Tests/Conformance/aria_v2_mission02_vectors.json");
    let fixture: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture_path).unwrap()).unwrap();
    let fixture_schema = fixture["catalog"]["optional_operations"]
        .as_array()
        .expect("fixture must have optional_operations")
        .iter()
        .find(|op| op["name"] == "memory")
        .expect("fixture must contain memory")["inputSchema"]
        .clone();
    assert_eq!(served_memory_input_schema(), fixture_schema);
}
