// codechi:test rit
//! The bench clock reads `MOOT_BENCH_EPOCH_NOW` once through a process-global
//! `OnceLock` and advances by 1000 ms per call. The test runs its body in a
//! fresh child and sets the variable before that child's first dispatch.

use std::sync::Arc;

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use locus_kit::filter::{HydrationLevel, RecallFrame};

const PINNED_ISO: &str = "2026-10-05T17:22:30Z";
const PINNED_MILLIS: i64 = 1_791_220_950_000;

fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("response must serialize");
    assert!(response.get("error").is_none(), "{name} transport error: {response}");
    assert_eq!(response["result"]["isError"], false, "{name} must succeed: {response}");
    let data = &response["result"]["structuredContent"]["data"];
    assert!(data.is_object(), "{name} must carry structured data: {response}");
    data.clone()
}

/// R-265 (K-433): run at P, then confirm at P+1000 ms. Promotion preserves the
/// branch row's `event_time` and re-captures it with the confirm `filed_at`.
/// Read raw i64 stamps, not `moot_memory_get`/`moot_memory_list`: a rendered
/// wire date can make a seconds-for-milliseconds stamp look valid, so the gate
/// checks the stored integers directly. The regression it must catch is the
/// Rust live-migration change that passed `now / 1000` (seconds) where the
/// stamps are milliseconds, dating promoted rows in 1970 (R-263, withdrawn by
/// R-265).
///
/// No Swift twin yet. The Swift migration seam takes the instant from its
/// caller: `packages/kits/CognitionKit/Sources/CognitionKit/MigrationBenchmark+ProcessPlan.swift:44`
/// captures with `branch.capture(frame, now: now)`, and `confirmPromotion`
/// (`MigrationBenchmark+ConfirmPromotionByID.swift:54`) takes `now`.
#[test]
fn migration_run_and_confirm_stamp_pinned_milliseconds() {
    // The bench clock OnceLock and counter are read by every tools/call.
    if crate::reexec::run_in_child() {
        return;
    }

    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PINNED_ISO);

    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle.clone();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let run = call(&dispatcher, "moot_migration_run", serde_json::json!({
        "corpusName": "test-corpus",
        "entries": [
            { "id": "e1", "content": "content one" },
            { "id": "e2", "content": "content two" }
        ],
        "plans": [{
            "name": "plan-alpha",
            "room": "test-room",
            "latticeCode": "000",
            "embeddingModelID": "test-model"
        }]
    }));
    let winner = run["winner_branch_id"].as_str()
        .expect("migration run must return a winning branch id");
    let confirmed = call(&dispatcher, "moot_migration_confirm", serde_json::json!({
        "winner_branch_id": winner,
        "discard_branch_ids": []
    }));
    assert_eq!(confirmed["status"], "promoted", "{confirmed}");

    let mut frame = RecallFrame::new(vec![]);
    frame.hydration_level = HydrationLevel::Full;
    let rows = coord.lock().expect("coordinator lock")
        .recall(&handle, frame, PINNED_MILLIS + 1_000)
        .expect("raw parent recall must succeed");
    let promoted: Vec<_> = rows.iter()
        .filter(|row| matches!(row.content.as_str(), "content one" | "content two"))
        .collect();
    assert_eq!(promoted.len(), 2, "both origin rows must be promoted into the parent");
    for content in ["content one", "content two"] {
        let row = promoted.iter().find(|row| row.content == content)
            .expect("each origin content must be present in the parent");
        assert_eq!(
            (row.event_time, row.filed_at),
            (PINNED_MILLIS, PINNED_MILLIS + 1_000),
            "{content}: raw (event_time, filed_at) must retain run/confirm epoch milliseconds"
        );
    }
}
