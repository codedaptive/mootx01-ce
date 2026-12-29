// codechi:test rit
//! Port parity: wrong-typed arguments and empty file content.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use crate::test_support::SelectedV2Session;

use super::support::{
    assert_refused_with, create_through_call, expect_refusal, invalid_argument_error, live_drawer_at, memory_call,
    session_with_memory, stored_content,
};

// --- Wrong types: the shared -32602 shape, nothing written ---

#[test]
fn wrong_typed_insert_line_is_invalid_argument() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/wi.txt", "L1\nL2");
    let outcome = memory_call(
        &session,
        &args! {"command" => "insert", "path" => "/memories/wi.txt", "insert_line" => "1", "insert_text" => "X"},
    );
    assert_refused_with(
        outcome,
        invalid_argument_error("insert_line", "Argument 'insert_line' must be an integer.", Some("Provide insert_line as an integer.")),
    );
    assert_eq!(stored_content(&session, "/memories/wi.txt"), "L1\nL2", "nothing is written");
}

#[test]
fn non_integer_insert_line_is_invalid_argument() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/ni.txt", "L1\nL2");
    let outcome = memory_call(
        &session,
        &args! {"command" => "insert", "path" => "/memories/ni.txt", "insert_line" => 1.5, "insert_text" => "X"},
    );
    assert_refused_with(
        outcome,
        invalid_argument_error("insert_line", "Argument 'insert_line' must be an integer.", Some("Provide insert_line as an integer.")),
    );
    assert_eq!(stored_content(&session, "/memories/ni.txt"), "L1\nL2", "nothing is written");
}

#[test]
fn wrong_typed_new_str_is_invalid_argument() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/ns.txt", "old text");
    let outcome = memory_call(
        &session,
        &args! {"command" => "str_replace", "path" => "/memories/ns.txt", "old_str" => "old", "new_str" => 5},
    );
    assert_refused_with(
        outcome,
        invalid_argument_error("new_str", "Argument 'new_str' must be a string.", Some("Provide new_str as a string.")),
    );
    assert_eq!(stored_content(&session, "/memories/ns.txt"), "old text", "nothing is replaced");
}

#[test]
fn null_file_text_is_invalid_argument() {
    let session = session_with_memory();
    let outcome = memory_call(
        &session,
        &args! {"command" => "create", "path" => "/memories/nul.txt", "file_text" => serde_json::Value::Null},
    );
    assert_refused_with(
        outcome,
        invalid_argument_error("file_text", "Argument 'file_text' must be a string.", Some("Provide file_text as a string.")),
    );
    assert!(live_drawer_at(&session, "/memories/nul.txt").is_none(), "nothing is filed");
}

#[test]
fn null_old_str_is_invalid_argument() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/o.txt", "keep");
    let outcome = memory_call(
        &session,
        &args! {"command" => "str_replace", "path" => "/memories/o.txt", "old_str" => serde_json::Value::Null, "new_str" => "x"},
    );
    assert_refused_with(
        outcome,
        invalid_argument_error("old_str", "Argument 'old_str' must be a string.", Some("Provide old_str as a string.")),
    );
    assert_eq!(stored_content(&session, "/memories/o.txt"), "keep", "nothing is replaced");
}

// --- Empty file content: the runner refuses an empty file, both ports ---

/// Ids of every drawer the session's default estate holds, live or withdrawn.
fn session_drawer_ids(session: &SelectedV2Session) -> std::collections::BTreeSet<String> {
    let coord = session.coord.lock().unwrap();
    coord
        .all_drawers(&session.default.handle)
        .expect("all_drawers must succeed")
        .into_iter()
        .map(|d| d.id)
        .collect()
}

#[test]
fn create_with_empty_file_text_is_refused() {
    let session = session_with_memory();
    let before = session_drawer_ids(&session);
    let reply = memory_call(
        &session,
        &args! {"command" => "create", "path" => "/memories/e.txt", "file_text" => ""},
    )
    .expect("an empty create must answer as an isError result, not a JSON-RPC error");
    expect_refusal(&reply, "Error: File content cannot be empty");
    assert_eq!(reply["content"].as_array().map(Vec::len), Some(1), "exactly one text block; got {reply}");
    assert_eq!(session_drawer_ids(&session), before, "a refused create files nothing");
    assert!(live_drawer_at(&session, "/memories/e.txt").is_none(), "the path does not exist after the refusal");
}

#[test]
fn str_replace_that_empties_file_is_refused() {
    let session = session_with_memory();
    create_through_call(&session, "/memories/s.txt", "abc");
    let before = session_drawer_ids(&session);
    let reply = memory_call(
        &session,
        &args! {"command" => "str_replace", "path" => "/memories/s.txt", "old_str" => "abc", "new_str" => ""},
    )
    .expect("an emptying str_replace must answer as an isError result, not a JSON-RPC error");
    expect_refusal(&reply, "Error: File content cannot be empty");
    assert_eq!(reply["content"].as_array().map(Vec::len), Some(1), "exactly one text block; got {reply}");
    assert_eq!(stored_content(&session, "/memories/s.txt"), "abc", "the file keeps its content");
    assert_eq!(session_drawer_ids(&session), before, "a refused edit files and withdraws nothing");
}
