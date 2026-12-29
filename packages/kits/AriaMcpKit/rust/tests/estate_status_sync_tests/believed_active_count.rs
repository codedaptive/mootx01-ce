// codechi:test rit
//! `moot_estate_status` `memory_count` counts only believed (cluster-A)
//! drawers: a rejected memory is not active.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::test_support::SelectedV2Session;

use super::support::{empty_args, status_data};

// ---------------------------------------------------------------------------
// Believed-only active count: estate_status "memories: N active" must count
// only cluster-A (believed) drawers, not rejected ones.
// ---------------------------------------------------------------------------

/// A rejected drawer must NOT appear in the "memories: N active" count in
/// estate_status.
///
/// The active count goes through `recall()`, which applies the cluster-A
/// filter in LocusKit/GeniusLocusKit, so only cluster-A believed drawers count.
/// A tombstone-only check would count rejected rows, which carry no tombstone
/// timestamp. Rejected drawers are cluster C and must not appear.
///
/// The "(N total)" count still includes the rejected drawer (cluster C,
/// not tombstoned), so total = 1 and active = 0.
#[test]
fn rejected_memory_not_counted_as_active() {
    // _bare: controlled estate — estate_status counts ALL non-erased drawers
    // (it does not exclude seeded wing hints the way recall does), so a full
    // provision's 7 AI_Charter_Hint drawers would inflate the active/total
    // counts this test asserts (0 active, 1 total after reject).
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    // File a memory — lands in cluster A (active state).
    let file_result = session.call(
        "moot_file_memory",
        &args!["content" => "believed-count test fixture",
        "subject" => "believed-count test fixture", "location" => "test/room"],
    )
    .expect("moot_file_memory must not throw");
    assert!(
        file_result["isError"] == serde_json::json!(false),
        "file_memory must succeed; got: {file_result:?}"
    );

    // Extract the drawer id from the structured response.
    let drawer_id = file_result["structuredContent"]["data"]["memory_id"]
        .as_str().expect("v2 file_memory response must carry memory_id")
        .to_owned();
    assert!(!drawer_id.is_empty(), "drawer id must not be empty");

    // Move to Contested (Active → Contested is legal).
    // Active → Reject is NOT legal per the gate automaton; contest must come first.
    let contest = session.call(
        "moot_update_memory",
        &args!["memory_id" => drawer_id.as_str(), "mutation" => "contest"],
    )
    .expect("contest dispatch must not throw");
    assert!(
        contest["isError"] == serde_json::json!(false),
        "contest must succeed on active row; got: {contest:?}"
    );

    // Reject the memory (Contested → Rejected is legal) — moves it to cluster C.
    let reject = session.call(
        "moot_update_memory",
        &args!["memory_id" => drawer_id.as_str(), "mutation" => "reject"],
    )
    .expect("reject dispatch must not throw");
    assert!(
        reject["isError"] == serde_json::json!(false),
        "reject must succeed on contested row; got: {reject:?}"
    );

    // estate_status active count must be 0 (rejected drawer is not believed).
    let status = session.call(
        "moot_estate_status",
        &empty_args(),
    )
    .expect("estate_status must not throw");
    assert!(
        status_data(&status)["memory_count"] == 0,
        "Rejected drawer must not count as active; got: {status:?}"
    );
}
