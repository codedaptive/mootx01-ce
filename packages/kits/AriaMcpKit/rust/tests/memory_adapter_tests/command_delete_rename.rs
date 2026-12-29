// codechi:test rit
//! The delete and rename commands through the direct adapter seam.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{call, is_error, seed_memory_file, text, with_memory_enabled};

// ---------------------------------------------------------------------------
// Command: delete
// ---------------------------------------------------------------------------

#[test]
fn delete_removes_file() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "gone.txt", "to be deleted", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {"command" => "delete", "path" => "/memories/gone.txt"},
            registry,
        );
        let t = text(&result);
        assert!(!is_error(&result), "delete of existing file must succeed; got: {t}");
        assert!(t.contains("Successfully deleted"), "{t}");

        // File must no longer be viewable.
        let view = call("memory", &args! {"command" => "view", "path" => "/memories/gone.txt"}, registry);
        assert!(text(&view).contains("does not exist"), "deleted file must not be viewable; got: {}", text(&view));
    });
}

#[test]
fn delete_refuses_nonexistent_path() {
    with_memory_enabled(|registry| {
        let result = call(
            "memory",
            &args! {"command" => "delete", "path" => "/memories/never.txt"},
            registry,
        );
        let t = text(&result);
        assert!(t.contains("does not exist"), "deleting a nonexistent path must error; got: {t}");
    });
}

#[test]
fn delete_refuses_root() {
    with_memory_enabled(|registry| {
        let result = call(
            "memory",
            &args! {"command" => "delete", "path" => "/memories"},
            registry,
        );
        let t = text(&result);
        assert!(
            t.contains("Cannot delete the memory root"),
            "deleting /memories must be refused; got: {t}"
        );
    });
}

// ---------------------------------------------------------------------------
// Command: rename
// ---------------------------------------------------------------------------

#[test]
fn rename_moves_content_to_new_path() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "original.txt", "file content", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {
                "command" => "rename",
                "old_path" => "/memories/original.txt",
                "new_path" => "/memories/renamed.txt"
            },
            registry,
        );
        let t = text(&result);
        assert!(!is_error(&result), "rename must succeed; got: {t}");
        assert!(t.contains("Successfully renamed"), "{t}");
        assert!(t.contains("/memories/original.txt"), "{t}");
        assert!(t.contains("/memories/renamed.txt"), "{t}");

        // Old path must be gone; new path must carry the content.
        let old_view = call("memory", &args! {"command" => "view", "path" => "/memories/original.txt"}, registry);
        assert!(text(&old_view).contains("does not exist"), "old path must be gone after rename; got: {}", text(&old_view));

        let new_view = call("memory", &args! {"command" => "view", "path" => "/memories/renamed.txt"}, registry);
        assert!(text(&new_view).contains("file content"), "new path must carry original content; got: {}", text(&new_view));
    });
}

#[test]
fn rename_refuses_collision_at_destination() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "src.txt", "source content", AdjectiveSensitivity::Normal);
        seed_memory_file(registry, "dst.txt", "destination content", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {
                "command" => "rename",
                "old_path" => "/memories/src.txt",
                "new_path" => "/memories/dst.txt"
            },
            registry,
        );
        let t = text(&result);
        assert!(
            t.contains("already exists"),
            "rename to an occupied destination must be refused; got: {t}"
        );
    });
}
