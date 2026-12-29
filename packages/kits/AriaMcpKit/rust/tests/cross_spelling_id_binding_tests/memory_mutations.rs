// codechi:test rit
//! Memory mutations resolve a drawer stored in Swift's uppercase spelling.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use locus_kit::adjectives::State;

use super::support::*;

#[test]
fn update_memory_resolves_a_drawer_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored = plant_swift_drawer(&session, &seed, A, "update target");

    let result = session
        .call(
            "moot_update_memory",
            &args!["memory_id" => A, "mutation" => "set_subject", "subject" => "renamed across spellings"],
        )
        .expect("update_memory must dispatch");
    assert!(is_success(&result), "update of a Swift-spelled drawer must succeed: {result}");
    assert_eq!(data(&result), &serde_json::json!({}), "a mutation reply names no id (R-370): {result}");
    assert_eq!(
        stored_drawer(&session, &stored).subject.as_deref(),
        Some("renamed across spellings"),
        "the stored row's subject must change"
    );
}

#[test]
fn confirm_memory_resolves_a_drawer_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored = plant_swift_drawer(&session, &seed, A, "confirm target");
    let before = format!("{:?}", stored_drawer(&session, &stored).confirmation());

    let result = session
        .call("moot_confirm_memory", &args!["memory_id" => A])
        .expect("confirm_memory must dispatch");
    assert!(is_success(&result), "confirm of a Swift-spelled drawer must succeed: {result}");
    assert_eq!(data(&result), &serde_json::json!({}), "a mutation reply names no id (R-370): {result}");
    let after = format!("{:?}", stored_drawer(&session, &stored).confirmation());
    assert_ne!(before, after, "the stored row's confirmation must change");
}

#[test]
fn withdraw_memory_resolves_a_drawer_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored = plant_swift_drawer(&session, &seed, A, "withdraw target");

    let result = session
        .call("moot_withdraw_memory", &args!["memory_id" => A, "reason" => "obsolete"])
        .expect("withdraw_memory must dispatch");
    assert!(is_success(&result), "withdraw of a Swift-spelled drawer must succeed: {result}");
    assert_eq!(
        stored_drawer(&session, &stored).state(),
        State::Withdrawn,
        "the stored row must now be withdrawn"
    );
}

#[test]
fn erase_memory_resolves_a_drawer_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    plant_swift_drawer(&session, &seed, A, "erase target");

    let result = session
        .call("moot_erase_memory", &args!["memory_id" => A, "confirmation" => true, "reason" => "test"])
        .expect("erase_memory must dispatch");
    assert!(is_success(&result), "erase of a Swift-spelled drawer must succeed: {result}");
    assert_eq!(
        result["structuredContent"]["meta"]["tombstonedCount"], 1,
        "exactly the Swift-spelled drawer must be tombstoned: {result}"
    );
    assert_eq!(data(&result)["outcome"], "tombstoned", "erase outcome: {result}");
}

#[test]
fn move_memory_resolves_a_drawer_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored = plant_swift_drawer(&session, &seed, A, "move target");
    let before = stored_drawer(&session, &stored).parent_node_id;

    let result = session
        .call("moot_move_memory", &args!["memory_id" => A, "wing" => "TargetWing", "room" => "target-room"])
        .expect("move_memory must dispatch");
    assert!(is_success(&result), "move of a Swift-spelled drawer must succeed: {result}");
    assert_eq!(data(&result), &serde_json::json!({}), "a move reply echoes no placement (R-370): {result}");
    assert_ne!(
        stored_drawer(&session, &stored).parent_node_id, before,
        "the stored row's placement must change"
    );
}
