// codechi:test rit
//! Memory mutations: update, withdraw, confirm and move.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{content_text, file_one_memory_v2};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

#[test]
fn update_memory_confirm_mutation_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "confirm target", "lab");

    let result = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(), "mutation" => "confirm"],
    )
    .expect("update_memory must not throw");
    assert!(is_success(&result), "confirm mutation must succeed; got: {result:?}");
    // The reply names no id: the caller sent it (R-370).
    assert_eq!(selected_data(&result), &serde_json::json!({}));
    assert_eq!(result["content"][0]["text"], "Updated memory.");
}

#[test]
fn update_memory_unknown_mutation_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "mutation kind check", "lab");
    let err = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(), "mutation" => "explode"],
    )
    .expect_err("unknown mutation must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn withdraw_memory_removes_from_unconfirmed_set() {
    // _bare: controlled estate — after withdrawing the one memory, search must
    // return "found 0"; the 7 seeded AI_Charter_Hint drawers would otherwise show.
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "withdraw target content", "lab");

    let result = session.call(
        "moot_withdraw_memory",
        &args!["memory_id" => id.as_str(), "reason" => "obsolete"],
    )
    .expect("withdraw_memory must not throw");
    assert!(is_success(&result), "withdraw must succeed; got: {result:?}");

    // Searching for the content should return 0 results after withdrawal.
    let search = session.call(
        "moot_memory_search",
        &args!["query" => "withdraw target content"],
    )
    .expect("search must succeed");
    assert!(selected_data(&search)["results"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn confirm_memory_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "confirm shortcut target", "lab");

    let result = session.call("moot_confirm_memory", &args!["memory_id" => id.as_str()])
        .expect("confirm_memory must not throw");
    assert!(is_success(&result), "confirm_memory must succeed; got: {result:?}");
    assert_eq!(selected_data(&result), &serde_json::json!({}));
    assert_eq!(content_text(&result), "Confirmed memory.");
}

#[test]
fn move_memory_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "move target content", "old-room");

    let result = session.call(
        "moot_move_memory",
        &args!["memory_id" => id.as_str(), "wing" => "default", "room" => "new-room"],
    )
    .expect("move_memory must not throw");
    assert!(is_success(&result), "move_memory must succeed; got: {result:?}");
    assert_eq!(selected_data(&result), &serde_json::json!({}));
    assert_eq!(content_text(&result), "Moved memory.");
}

/// move_memory must honour the `wing` argument.
///
/// Files a memory into "OriginWing", then moves it to "TargetWing" via
/// `moot_move_memory`. Verifies:
///   1. The success text confirms the move without echoing arguments.
///   2. A recall scoped to "TargetWing" finds the memory.
///   3. A recall scoped to "OriginWing" returns zero hits.
#[test]
fn move_memory_reanchors_to_the_target_wing_durably() {
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "durable target wing compass", "origin-room");

    let moved = session.call(
        "moot_move_memory",
        &args!["memory_id" => id.as_str(), "wing" => "TargetWing", "room" => "target-room"],
    ).expect("move_memory must render a public receipt");
    assert!(is_success(&moved), "move must succeed: {moved:?}");
    assert_eq!(selected_data(&moved), &serde_json::json!({}));
    assert_eq!(content_text(&moved), "Moved memory.");

    let target = session.call(
        "moot_memory_search",
        &args!["query" => "durable target wing compass", "wing" => "TargetWing"],
    ).expect("target-wing search must render a receipt");
    assert!(is_success(&target), "target-wing search must succeed: {target:?}");
    assert!(selected_data(&target)["results"].as_array().expect("target results").iter()
        .any(|row| row["memory_id"] == id), "target wing must retain the moved memory: {target:?}");

    let origin = session.call(
        "moot_memory_search",
        &args!["query" => "durable target wing compass", "wing" => "Agentic Memory"],
    ).expect("origin-wing search must render a receipt");
    assert!(selected_data(&origin)["results"].as_array().expect("origin results").iter()
        .all(|row| row["memory_id"] != id), "origin wing must no longer expose the moved memory: {origin:?}");
}
