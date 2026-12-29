// codechi:test rit
//! The size cap measures the resulting content of create, str_replace and insert.

use std::collections::BTreeMap;
use serving_lib::JsonValue;

use super::support::{
    call, create_file, drawer_ids, expect_refusal, is_error, text, view_text, with_memory_enabled, CAP, CAP_REFUSAL,
};

// --- The size cap measures the resulting content ---

#[test]
fn str_replace_over_cap_is_refused() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/cap.txt", "a");
        let before = drawer_ids(registry);
        let r = call("memory", &args! {"command" => "str_replace", "path" => "/memories/cap.txt", "old_str" => "a", "new_str" => "b".repeat(CAP + 1)}, registry);
        expect_refusal(&r, CAP_REFUSAL);
        assert_eq!(drawer_ids(registry), before, "a refused edit must not file a drawer");
        assert_eq!(view_text(registry, "/memories/cap.txt"),
            "Here's the content of /memories/cap.txt with line numbers:\n     1\ta");
    });
}

#[test]
fn str_replace_at_cap_is_accepted() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/cap.txt", "a");
        let body = "b".repeat(CAP);
        let r = call("memory", &args! {"command" => "str_replace", "path" => "/memories/cap.txt", "old_str" => "a", "new_str" => body.clone()}, registry);
        assert!(!is_error(&r));
        assert_eq!(text(&r), "The memory file has been edited.");
        let shown = view_text(registry, "/memories/cap.txt");
        assert!(shown == format!("Here's the content of /memories/cap.txt with line numbers:\n     1\t{body}"),
            "the 102400-byte body must be stored whole; shown {} bytes", shown.len());
    });
}

#[test]
fn insert_over_cap_is_refused() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/cap.txt", "a");
        let before = drawer_ids(registry);
        // "a", a newline, then CAP - 1 bytes: CAP + 1 bytes.
        let r = call("memory", &args! {"command" => "insert", "path" => "/memories/cap.txt", "insert_line" => 1, "insert_text" => "b".repeat(CAP - 1)}, registry);
        expect_refusal(&r, CAP_REFUSAL);
        assert_eq!(drawer_ids(registry), before, "a refused insert must not file a drawer");
        assert_eq!(view_text(registry, "/memories/cap.txt"),
            "Here's the content of /memories/cap.txt with line numbers:\n     1\ta");
    });
}

#[test]
fn insert_at_cap_is_accepted() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/cap.txt", "a");
        let body = "b".repeat(CAP - 2);
        let r = call("memory", &args! {"command" => "insert", "path" => "/memories/cap.txt", "insert_line" => 1, "insert_text" => body.clone()}, registry);
        assert!(!is_error(&r));
        assert_eq!(text(&r), "The file /memories/cap.txt has been edited.");
        let shown = view_text(registry, "/memories/cap.txt");
        assert!(shown == format!("Here's the content of /memories/cap.txt with line numbers:\n     1\ta\n     2\t{body}"),
            "the 102400-byte content must be stored whole; shown {} bytes", shown.len());
    });
}

#[test]
fn create_at_cap_is_accepted() {
    with_memory_enabled(|registry| {
        let body = "b".repeat(CAP);
        create_file(registry, "/memories/cap.txt", &body);
        let shown = view_text(registry, "/memories/cap.txt");
        assert!(shown == format!("Here's the content of /memories/cap.txt with line numbers:\n     1\t{body}"),
            "the 102400-byte body must be stored whole; shown {} bytes", shown.len());
    });
}
