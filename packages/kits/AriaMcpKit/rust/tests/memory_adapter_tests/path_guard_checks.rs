// codechi:test rit
//! Port parity: path guard check 1 to check 5, full error objects.

use std::collections::BTreeMap;
use serving_lib::JsonValue;

use super::support::{assert_refused_with, invalid_argument_error, memory_call, session_with_memory};

// --- Path guard, check 1 to check 5: full error objects ---

#[test]
fn path_guard_check1_absent_path() {
    let session = session_with_memory();
    let outcome = memory_call(&session, &args! {"command" => "view"});
    assert_refused_with(
        outcome,
        invalid_argument_error("path", "Missing required argument 'path'.", Some("Provide a non-null value for path.")),
    );
}

#[test]
fn path_guard_check1_null_path() {
    let session = session_with_memory();
    let outcome = memory_call(
        &session,
        &args! {"command" => "view", "path" => serde_json::Value::Null},
    );
    assert_refused_with(
        outcome,
        invalid_argument_error("path", "Argument 'path' must be a string.", Some("Provide path as a string.")),
    );
}

#[test]
fn path_guard_check1_non_string_path() {
    let session = session_with_memory();
    let outcome = memory_call(&session, &args! {"command" => "view", "path" => 3});
    assert_refused_with(
        outcome,
        invalid_argument_error("path", "Argument 'path' must be a string.", Some("Provide path as a string.")),
    );
}

#[test]
fn path_guard_check2_url_encoded() {
    let session = session_with_memory();
    let outcome = memory_call(&session, &args! {"command" => "view", "path" => "/memories/%2e%2e/x"});
    assert_refused_with(
        outcome,
        invalid_argument_error("path", "URL-encoded traversal in path: /memories/%2e%2e/x", None),
    );
}

#[test]
fn path_guard_check3_traversal() {
    let session = session_with_memory();
    let outcome = memory_call(&session, &args! {"command" => "view", "path" => "/memories/../x"});
    assert_refused_with(
        outcome,
        invalid_argument_error("path", "Path traversal detected: /memories/../x", None),
    );
}

#[test]
fn path_guard_check4_outside_root() {
    let session = session_with_memory();
    let outcome = memory_call(&session, &args! {"command" => "view", "path" => "/etc/passwd"});
    assert_refused_with(
        outcome,
        invalid_argument_error("path", "Path must start with /memories: /etc/passwd", None),
    );
}

#[test]
fn path_guard_check5_hidden() {
    let session = session_with_memory();
    let outcome = memory_call(&session, &args! {"command" => "view", "path" => "/memories/.secret"});
    assert_refused_with(
        outcome,
        invalid_argument_error("path", "Hidden path components not allowed: /memories/.secret", None),
    );
}
