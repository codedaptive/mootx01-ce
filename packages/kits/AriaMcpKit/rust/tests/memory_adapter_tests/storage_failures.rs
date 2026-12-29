// codechi:test rit
//! Port parity: storage failures, end to end through tools/call.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JSONRPCError;
use crate::scratch::ScratchDir;
use crate::test_support::SelectedV2Session;

use super::support::{
    create_through_call, is_error, live_drawer_at, memory_call, session_with_memory, stored_content, text,
};

/// The outcome must be an `isError` result whose text is exactly `expected`.
fn assert_storage_failure(outcome: Result<serde_json::Value, JSONRPCError>, expected: &str) {
    let reply = outcome.expect("a storage failure must be an isError result, not a JSON-RPC error");
    assert!(is_error(&reply), "a storage failure must be isError:true; got {reply}");
    assert_eq!(text(&reply), expected, "the storage failure text");
}

// --- Storage failures, end to end through tools/call ---

/// A transient SQLite session: real file-backed writes without federation identity setup.
fn file_backed_session(scratch: &ScratchDir) -> SelectedV2Session {
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    let registry = EstateRegistry::new_sqlite_with(&path, "memory-tool-tests", aria_mcp::estate_registry::EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("open the file-backed estate");
    SelectedV2Session::new_with_memory_enabled(registry)
}

/// Make every INSERT or UPDATE on the `drawers` table abort, as a failing
/// write would. Reads of the table still succeed.
fn abort_drawer_writes(scratch: &ScratchDir, verb: &str) {
    let path = scratch.join("estate.sqlite");
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization refused for the estate file")
        .expect("open the estate file");
    conn.execute_batch(&format!(
        "CREATE TRIGGER abort_drawer_{} BEFORE {verb} ON drawers \
         BEGIN SELECT RAISE(ABORT, 'injected storage failure'); END;",
        verb.to_lowercase(),
    ))
    .expect("create the abort trigger");
}

#[test]
fn storage_failure_while_reading_wing_is_error_result() {
    let session = session_with_memory();
    {
        let mut coord = session.coord.lock().unwrap();
        coord
            .quiesce(&session.default.handle)
            .expect("the default estate must quiesce");
    }
    let outcome = memory_call(&session, &args! {"command" => "view", "path" => "/memories"});
    assert_storage_failure(outcome, "Error: storage failure while reading the memories wing");
}

#[test]
fn storage_failure_while_filing_is_error_result() {
    let scratch = ScratchDir::new("memory_tool_filing");
    let session = file_backed_session(&scratch);
    abort_drawer_writes(&scratch, "INSERT");
    let outcome = memory_call(
        &session,
        &args! {"command" => "create", "path" => "/memories/s.txt", "file_text" => "filed"},
    );
    assert_storage_failure(outcome, "Error: storage failure while filing /memories/s.txt");
    assert!(live_drawer_at(&session, "/memories/s.txt").is_none(), "a failed filing leaves no drawer");
}

#[test]
fn storage_failure_while_withdrawing_is_error_result() {
    let scratch = ScratchDir::new("memory_tool_withdrawing");
    let session = file_backed_session(&scratch);
    create_through_call(&session, "/memories/d.txt", "kept");
    abort_drawer_writes(&scratch, "UPDATE");
    let outcome = memory_call(&session, &args! {"command" => "delete", "path" => "/memories/d.txt"});
    assert_storage_failure(outcome, "Error: storage failure while withdrawing /memories/d.txt");
    assert_eq!(stored_content(&session, "/memories/d.txt"), "kept", "a failed withdraw leaves the drawer live");
}
