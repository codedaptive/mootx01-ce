// codechi:test rit
//! Every runner refusal is isError true, its text unchanged.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{
    call, create_file, drawer_ids, expect_refusal, seed_memory_file, with_memory_enabled, CAP, CAP_REFUSAL,
};

// --- Every runner refusal is isError true, its text unchanged ---

#[test]
fn refusal_unknown_command() {
    with_memory_enabled(|registry| {
        let r = call("memory", &args! {"command" => "frobnicate", "path" => "/memories/a.txt"}, registry);
        expect_refusal(&r, "Error: unknown command frobnicate");
    });
}

#[test]
fn refusal_view_over_line_limit() {
    with_memory_enabled(|registry| {
        // 999,999 newlines split into 1,000,000 lines.
        seed_memory_file(registry, "big.txt", &"\n".repeat(999_999), AdjectiveSensitivity::Normal);
        let r = call("memory", &args! {"command" => "view", "path" => "/memories/big.txt"}, registry);
        expect_refusal(&r, "File /memories/big.txt exceeds maximum line limit of 999,999 lines.");
    });
}

#[test]
fn refusal_create_over_cap() {
    with_memory_enabled(|registry| {
        let before = drawer_ids(registry);
        let body = "b".repeat(CAP + 1);
        let r = call("memory", &args! {"command" => "create", "path" => "/memories/cap.txt", "file_text" => body}, registry);
        expect_refusal(&r, CAP_REFUSAL);
        assert_eq!(drawer_ids(registry), before, "a refused create must file nothing");
    });
}

#[test]
fn refusal_create_already_exists() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/e.txt", "x");
        let r = call("memory", &args! {"command" => "create", "path" => "/memories/e.txt", "file_text" => "y"}, registry);
        expect_refusal(&r, "Error: File /memories/e.txt already exists");
    });
}

#[test]
fn refusal_str_replace_path_missing() {
    with_memory_enabled(|registry| {
        let r = call("memory", &args! {"command" => "str_replace", "path" => "/memories/no.txt", "old_str" => "a", "new_str" => "b"}, registry);
        expect_refusal(&r, "Error: The path /memories/no.txt does not exist. Please provide a valid path.");
    });
}

#[test]
fn refusal_str_replace_no_match() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/s.txt", "hello");
        let r = call("memory", &args! {"command" => "str_replace", "path" => "/memories/s.txt", "old_str" => "zzz", "new_str" => "b"}, registry);
        expect_refusal(&r, "No replacement was performed, old_str `zzz` did not appear verbatim in /memories/s.txt.");
    });
}

#[test]
fn refusal_str_replace_multiple_matches() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/s.txt", "aa\nbb\naa");
        let r = call("memory", &args! {"command" => "str_replace", "path" => "/memories/s.txt", "old_str" => "aa", "new_str" => "b"}, registry);
        expect_refusal(&r, "No replacement was performed. Multiple occurrences of old_str `aa` in lines: 1, 3. Please ensure it is unique");
    });
}

#[test]
fn refusal_insert_path_missing() {
    with_memory_enabled(|registry| {
        let r = call("memory", &args! {"command" => "insert", "path" => "/memories/no.txt", "insert_line" => 0, "insert_text" => "x"}, registry);
        expect_refusal(&r, "Error: The path /memories/no.txt does not exist");
    });
}

#[test]
fn refusal_insert_line_out_of_range() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/i.txt", "one");
        let r = call("memory", &args! {"command" => "insert", "path" => "/memories/i.txt", "insert_line" => 5, "insert_text" => "x"}, registry);
        expect_refusal(&r, "Error: Invalid `insert_line` parameter: 5. It should be within the range of lines of the file: [0, 1]");
    });
}

#[test]
fn refusal_delete_path_missing() {
    with_memory_enabled(|registry| {
        let r = call("memory", &args! {"command" => "delete", "path" => "/memories/no.txt"}, registry);
        expect_refusal(&r, "Error: The path /memories/no.txt does not exist");
    });
}

#[test]
fn refusal_rename_source_missing() {
    with_memory_enabled(|registry| {
        let r = call("memory", &args! {"command" => "rename", "old_path" => "/memories/no.txt", "new_path" => "/memories/y.txt"}, registry);
        expect_refusal(&r, "Error: The path /memories/no.txt does not exist");
    });
}

#[test]
fn refusal_rename_destination_exists() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/a.txt", "a");
        create_file(registry, "/memories/b.txt", "b");
        let r = call("memory", &args! {"command" => "rename", "old_path" => "/memories/a.txt", "new_path" => "/memories/b.txt"}, registry);
        expect_refusal(&r, "Error: The destination /memories/b.txt already exists");
    });
}
