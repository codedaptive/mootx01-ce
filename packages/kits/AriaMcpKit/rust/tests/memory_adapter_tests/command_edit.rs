// codechi:test rit
//! The str_replace and insert commands through the direct adapter seam.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{
    call, create_file, drawer_ids, expect_refusal, is_error, seed_memory_file, text, view_text, with_memory_enabled,
};

// ---------------------------------------------------------------------------
// Command: str_replace
// ---------------------------------------------------------------------------

#[test]
fn str_replace_replaces_unique_occurrence() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "doc.txt", "the quick brown fox", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {
                "command" => "str_replace",
                "path" => "/memories/doc.txt",
                "old_str" => "quick brown",
                "new_str" => "slow red"
            },
            registry,
        );
        let t = text(&result);
        assert!(!is_error(&result), "str_replace must succeed; got: {t}");
        assert!(t.contains("edited"), "{t}");

        // File content must reflect the replacement.
        let view = call("memory", &args! {"command" => "view", "path" => "/memories/doc.txt"}, registry);
        assert!(text(&view).contains("slow red"), "replacement must be visible; got: {}", text(&view));
        assert!(!text(&view).contains("quick brown"), "old text must be gone; got: {}", text(&view));
    });
}

#[test]
fn str_replace_refuses_absent_old_str() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "doc.txt", "hello", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {
                "command" => "str_replace",
                "path" => "/memories/doc.txt",
                "old_str" => "not present",
                "new_str" => "replacement"
            },
            registry,
        );
        let t = text(&result);
        assert!(
            t.contains("did not appear verbatim"),
            "str_replace with absent old_str must report no match; got: {t}"
        );
    });
}

#[test]
fn str_replace_refuses_ambiguous_old_str() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "dup.txt", "aa bb aa", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {
                "command" => "str_replace",
                "path" => "/memories/dup.txt",
                "old_str" => "aa",
                "new_str" => "xx"
            },
            registry,
        );
        let t = text(&result);
        assert!(
            t.contains("Multiple occurrences"),
            "str_replace with duplicate old_str must be refused; got: {t}"
        );
    });
}

// ---------------------------------------------------------------------------
// Command: insert
// ---------------------------------------------------------------------------

#[test]
fn insert_after_line_zero_prepends() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "list.txt", "line A\nline B", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {
                "command" => "insert",
                "path" => "/memories/list.txt",
                "insert_line" => 0,
                "insert_text" => "line ZERO"
            },
            registry,
        );
        let t = text(&result);
        assert!(!is_error(&result), "insert at line 0 must succeed; got: {t}");
        assert!(t.contains("edited"), "{t}");

        let view = call("memory", &args! {"command" => "view", "path" => "/memories/list.txt"}, registry);
        let content = text(&view);
        // "line ZERO" must appear before "line A".
        let zero_pos = content.find("line ZERO").expect("inserted text must be present");
        let a_pos = content.find("line A").expect("original line A must be present");
        assert!(zero_pos < a_pos, "prepended text must come before original content; content: {content}");
    });
}

#[test]
fn insert_out_of_range_returns_error() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "short.txt", "one line", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {
                "command" => "insert",
                "path" => "/memories/short.txt",
                "insert_line" => 999,
                "insert_text" => "too far"
            },
            registry,
        );
        let t = text(&result);
        assert!(
            t.contains("Invalid `insert_line`"),
            "out-of-range insert_line must produce a range error; got: {t}"
        );
    });
}

/// A negative `insert_line` is refused with its signed value. The argument
/// arrives as an i64 and must be range-checked before any cast to usize, or the
/// reply names the wrapped value instead of the one the caller sent.
#[test]
fn insert_negative_line_is_refused_with_signed_value() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/neg.txt", "a\nb");
        let before = drawer_ids(registry);
        let r = call(
            "memory",
            &args! {"command" => "insert", "path" => "/memories/neg.txt", "insert_line" => -1, "insert_text" => "x"},
            registry,
        );
        expect_refusal(
            &r,
            "Error: Invalid `insert_line` parameter: -1. It should be within the range of lines of the file: [0, 2]",
        );
        assert_eq!(drawer_ids(registry), before, "a refused insert must not file a drawer");
        assert_eq!(
            view_text(registry, "/memories/neg.txt"),
            "Here's the content of /memories/neg.txt with line numbers:\n     1\ta\n     2\tb",
        );
    });
}
