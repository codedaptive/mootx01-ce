// codechi:test rit
//! Missing required arguments and root-directory protection: isError text results.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{call, expect_refusal, seed_memory_file, with_memory_enabled};

// ---------------------------------------------------------------------------
// Missing arguments: an absent required argument is an isError text result
// instead of a JSON-RPC protocol error
// ---------------------------------------------------------------------------

/// Missing 'command' is an isError text result, not a JSON-RPC protocol error.
#[test]
fn refusal_missing_command() {
    with_memory_enabled(|registry| {
        // The direct adapter must not throw; the result must be a text result.
        let result = call("memory", &args! {}, registry);
        expect_refusal(&result, "Error: missing or invalid 'command' parameter");
    });
}

/// Missing 'file_text' in create is an isError text result.
#[test]
fn refusal_create_missing_file_text() {
    with_memory_enabled(|registry| {
        let result = call(
            "memory",
            &args! {"command" => "create", "path" => "/memories/x.txt"},
            registry,
        );
        expect_refusal(&result, "Error: missing 'file_text' parameter");
    });
}

/// Missing 'old_str' in str_replace is an isError text result.
#[test]
fn refusal_str_replace_missing_old_str() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "sr.txt", "hello", AdjectiveSensitivity::Normal);
        let result = call(
            "memory",
            &args! {"command" => "str_replace", "path" => "/memories/sr.txt"},
            registry,
        );
        expect_refusal(&result, "Error: missing 'old_str' parameter");
    });
}

/// Missing 'insert_line' in insert is an isError text result, not a silent
/// prepend.
#[test]
fn refusal_insert_missing_insert_line() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "il.txt", "line A", AdjectiveSensitivity::Normal);
        let result = call(
            "memory",
            &args! {
                "command" => "insert",
                "path" => "/memories/il.txt",
                "insert_text" => "new line"
            },
            registry,
        );
        expect_refusal(&result, "Error: missing 'insert_line' parameter");
    });
}

/// Missing 'insert_text' in insert is an isError text result.
#[test]
fn refusal_insert_missing_insert_text() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "it.txt", "line A", AdjectiveSensitivity::Normal);
        let result = call(
            "memory",
            &args! {
                "command" => "insert",
                "path" => "/memories/it.txt",
                "insert_line" => 0
            },
            registry,
        );
        expect_refusal(&result, "Error: missing 'insert_text' parameter");
    });
}

// ---------------------------------------------------------------------------
// Root-directory protection: an isError text result
// ---------------------------------------------------------------------------

/// Deleting /memories is refused with an isError text result.
#[test]
fn refusal_delete_root() {
    with_memory_enabled(|registry| {
        let result = call(
            "memory",
            &args! {"command" => "delete", "path" => "/memories"},
            registry,
        );
        expect_refusal(&result, "Error: Cannot delete the memory root directory");
    });
}

/// Renaming /memories is refused with an isError text result.
#[test]
fn refusal_rename_root() {
    with_memory_enabled(|registry| {
        let result = call(
            "memory",
            &args! {
                "command" => "rename",
                "old_path" => "/memories",
                "new_path" => "/memories/moved"
            },
            registry,
        );
        expect_refusal(&result, "Error: Cannot rename the memory root directory");
    });
}
