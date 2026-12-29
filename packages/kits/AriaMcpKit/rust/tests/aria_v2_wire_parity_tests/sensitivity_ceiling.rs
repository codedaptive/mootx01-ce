// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use super::support::{file_api, get_full, link_api, seed_normal};

// ---------------------------------------------------------------------------
// A1 — sensitivity_ceiling() must default to Elevated, not Normal.
//
// load_tunnels() filters out Elevated-endpoint tunnels when the ceiling is
// Normal (raw 0 < raw 16). The default is Elevated (raw 16), matching the
// Swift port, so Elevated endpoints pass.
//
// Under a Normal default the Elevated endpoint tunnel is filtered out and the
// length assertion fails.
// ---------------------------------------------------------------------------

#[test]
fn sensitivity_ceiling_defaults_to_elevated_so_elevated_endpoint_tunnels_appear() {
    // Seed the Normal-sensitivity source before handing the registry to the
    // Dispatcher (the source id is needed for the get_full call later).
    let registry = EstateRegistry::new_inmemory();
    let source_id = seed_normal(&registry, "Source — Normal sensitivity.");
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let target_id = file_api(&dispatcher, "Target — Elevated sensitivity.", Some("elevated"));
    link_api(&dispatcher, &source_id, &target_id, "references");

    let mem = get_full(&dispatcher, &source_id);
    let tunnels = mem["tunnels"].as_array()
        .expect("tunnels key must be present at depth:full");
    assert_eq!(
        tunnels.len(), 1,
        "Elevated-endpoint tunnel must appear when ceiling defaults to Elevated; \
         got tunnels = {:?}", mem["tunnels"]
    );
}
