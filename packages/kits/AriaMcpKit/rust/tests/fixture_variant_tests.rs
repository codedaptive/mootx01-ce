// codechi:test rit
mod environment_restore;

use std::path::Path;

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;

use environment_restore::EnvironmentRestore;

#[test]
fn fixture_variants_match_live_catalogs() {
    // MOOTX01_VAULT and MOOTX01_MEMORY_TOOL are read by every Dispatcher::new and inherited by children.
    if crate::reexec::run_in_child() {
        return;
    }

    // Only this test runs in the child; unrelated catalog readers stay in the parent.
    let _restore = EnvironmentRestore::capture();

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .expect("rust manifest must sit beneath AriaMcpKit")
        .join("Tests/Conformance/aria_v2_mission02_vectors.json");
    let fixture: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&fixture_path)
            .unwrap_or_else(|error| panic!("read {}: {error}", fixture_path.display())),
    )
    .expect("shared ARIA v2 mission02 vectors must be valid JSON");
    let variants = fixture["catalog"]["catalog_variants"]
        .as_array()
        .expect("catalog_variants must be an array");
    assert_eq!(variants.len(), 4, "fixture must contain the four gated variants");

    // Only dispatcher construction samples the gates; the estate is unchanged by tools/list.
    let registry = EstateRegistry::new_inmemory();
    for variant in variants {
        let id = variant["id"].as_str().expect("variant id must be a string");
        let (vault, memory) = match id {
            "vault_on_memory_off" => ("1", "0"),
            "vault_off_memory_off" => ("0", "0"),
            "vault_on_memory_on" => ("1", "1"),
            "vault_off_memory_on" => ("0", "1"),
            unknown => panic!("unrecognized fixture variant {unknown}"),
        };
        std::env::set_var("MOOTX01_VAULT", vault);
        std::env::set_var("MOOTX01_MEMORY_TOOL", memory);

        let dispatcher = Dispatcher::new(
            registry.clone(),
            "ARIA_MCP_Rust",
            "test",
            "fixture-variants",
            None,
        );
        let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/list"
        })).unwrap())
        .expect("tools/list request must decode");
        let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
            .expect("tools/list response must serialize");
        let live_names: Vec<String> = response["result"]["tools"]
            .as_array()
            .expect("tools/list result must contain tools")
            .iter()
            .map(|tool| tool["name"].as_str().expect("tool name must be a string").to_owned())
            .collect();
        let expected_names: Vec<String> = variant["tools"]
            .as_array()
            .expect("variant tools must be an array")
            .iter()
            .map(|name| name.as_str().expect("fixture tool name must be a string").to_owned())
            .collect();
        let expected_count = variant["expected_tool_count"]
            .as_u64()
            .expect("expected_tool_count must be an integer") as usize;

        assert_eq!(
            (live_names.len(), live_names),
            (expected_count, expected_names),
            "{id} must match the exact ordered tools/list roster and count"
        );
    }
}
