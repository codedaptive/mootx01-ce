// codechi:test rit
//! A memory filed through dispatch survives a registry drop and reopen.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::test_support::SelectedV2Session;

use super::support::temp_sqlite_path;

// ---------------------------------------------------------------------------
// Persistence round-trip — dispatch layer
// ---------------------------------------------------------------------------

/// Full persistence round-trip: file a memory via dispatch, drop the registry
/// (flushes WAL to main file), open a new registry at the same path, and
/// verify the memory is recoverable via moot_memory_search.
///
/// This is the canonical SQLite persistence invariant for the server: data
/// filed during one server process survives restart and is visible to the
/// next process opening the same path.
// slow: SQLite filing, close, reopen and live recall prove durability (9.044 s baseline solo).
#[test]
fn persistence_round_trip_capture_then_reopen_then_recall() {
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("roundtrip");

    // --- Pass 1: file a memory. ---
    let filed_id = {
        let session = SelectedV2Session::new(
            EstateRegistry::new_sqlite(&path, "test-owner").expect("pass-1 open must succeed"),
        );

        let a = args![
            "content" => "persistent content for round-trip test",
        "subject" => "persistent content for round-trip test",
            "location" => "persistence-room"
        ];
        let result = session.call("moot_file_memory", &a).expect("capture must succeed");
        let id = result["structuredContent"]["data"]["memory_id"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        assert!(!id.is_empty(), "filed memory id must be non-empty");
        id
        // registry drops here — SQLite WAL should flush to main file.
    };

    // --- Pass 2: open a new registry at the same path and search. ---
    {
        let session = SelectedV2Session::new(
            EstateRegistry::new_sqlite(&path, "test-owner").expect("pass-2 reopen must succeed"),
        );

        let search_a = args!["query" => "persistent content"];
        let search_result = session.call("moot_memory_search", &search_a).expect("search must succeed");
        let rows = search_result["structuredContent"]["data"]["results"]
            .as_array()
            .expect("selected-v2 search rows");

        // The persisted memory must survive reopen and be found. A reopened
        // SQLite estate also re-seeds the seven default wings (each an
        // AI_Charter_Hint memory, a normal drawer) — so the count is not
        // exactly 1. The id + content assertions below prove THIS memory
        // round-tripped; here we only require the search found something.
        assert!(
            !rows.is_empty(),
            "reopen must find the persisted memory; got: {search_result}"
        );
        assert!(
            rows.iter().any(|row| row["memory_id"] == filed_id),
            "search result must include the filed memory id {filed_id}; got: {search_result}"
        );
        assert!(
            rows.iter().any(|row| row["subject"] == "persistent content for round-trip test"),
            "search result must include memory subject; got: {search_result}"
        );
    }

}
