// codechi:test zit
//! The `moot_file_memory` reply's event time under a pinned bench clock.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

#[path = "../contradictions_support.rs"]
mod contradictions_support;
use contradictions_support::{call, PROPOSE_PINNED_ISO};

/// With the bench clock pinned, a filing that omits `event_time` replies with the
/// event time the estate stored on the drawer, in whole UTC seconds. Runs in a
/// fresh process because the bench clock reads `MOOT_BENCH_EPOCH_NOW` once per
/// process.
#[test]
fn file_memory_reply_event_time_is_the_stored_drawers_under_the_bench_clock() {
    if crate::reexec::run_in_child() {
        return;
    }
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PROPOSE_PINNED_ISO);

    let registry = EstateRegistry::new_inmemory();
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let filed = call(&dispatcher, "moot_file_memory", serde_json::json!({
        "content": "bench clock filing", "subject": "bench clock filing", "location": "bench/clock",
    }));
    assert_eq!(filed["result"]["isError"], false, "{filed}");
    let data = &filed["result"]["structuredContent"]["data"];
    let memory_id = data["memory_id"].as_str().expect("minted memory id");
    let drawer = store.get_drawer(memory_id).expect("read the drawer").expect("the drawer is stored");
    assert_eq!(data["event_time"], aria_mcp::result_composer::iso8601_flex(drawer.event_time), "{filed}");
    assert_eq!(data["sensitivity"], format!("{:?}", drawer.adjective_sensitivity()).to_lowercase(), "{filed}");
}
