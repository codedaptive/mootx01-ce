// codechi:test rit
//! The env gate, and the view and create commands through the direct adapter seam.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use aria_mcp::{estate_registry::EstateRegistry, memory_adapter::dispatch_memory};
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{call, expect_refusal, is_error, seed_memory_file, text, with_memory_enabled, NOW_MS};

// ---------------------------------------------------------------------------
// Env gate
// ---------------------------------------------------------------------------

/// With the memory tool disabled, dispatch is refused.
#[test]
fn env_gate_absent_refuses_dispatch() {
    let registry = EstateRegistry::new_inmemory_bare();
    let result = dispatch_memory(
        &args! {"command" => "view", "path" => "/memories"},
        &registry,
        false,
        NOW_MS,
    )
    .expect("adapter must return a tool result, not a transport error");
    let t = text(&result);
    assert!(
        t.contains("disabled"),
        "absent MOOTX01_MEMORY_TOOL must produce a disabled refusal; got: {t}"
    );
    assert!(is_error(&result), "refusal must be isError:true; got: {result:?}");
}

// ---------------------------------------------------------------------------
// Command: view (directory listing)
// ---------------------------------------------------------------------------

#[test]
fn view_root_lists_files() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "alpha.txt", "alpha content", AdjectiveSensitivity::Normal);
        seed_memory_file(registry, "beta.txt", "beta content", AdjectiveSensitivity::Normal);

        let result = call("memory", &args! {"command" => "view", "path" => "/memories"}, registry);
        let t = text(&result);
        assert!(!is_error(&result), "view /memories must succeed; got: {t}");
        assert!(t.contains("/memories/alpha.txt"), "{t}");
        assert!(t.contains("/memories/beta.txt"), "{t}");
        assert!(
            t.contains("Here're the files and directories"),
            "must use the canonical listing header; got: {t}"
        );
    });
}

// ---------------------------------------------------------------------------
// Command: view (file content with line numbers)
// ---------------------------------------------------------------------------

#[test]
fn view_file_returns_numbered_content() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "notes.txt", "line one\nline two\nline three", AdjectiveSensitivity::Normal);

        let result = call("memory", &args! {"command" => "view", "path" => "/memories/notes.txt"}, registry);
        let t = text(&result);
        assert!(!is_error(&result), "view of existing file must succeed; got: {t}");
        assert!(t.contains("line one"), "{t}");
        assert!(t.contains("line two"), "{t}");
        // Line numbers must be present (format: "     1\t").
        assert!(t.contains("1\t"), "output must include line numbers; got: {t}");
        assert!(
            t.contains("Here's the content of /memories/notes.txt with line numbers:"),
            "must use canonical content header; got: {t}"
        );
    });
}

/// View of a missing path is an isError refusal with its text unchanged.
#[test]
fn refusal_view_path_missing() {
    with_memory_enabled(|registry| {
        let result = call("memory", &args! {"command" => "view", "path" => "/memories/ghost.txt"}, registry);
        expect_refusal(&result, "The path /memories/ghost.txt does not exist. Please provide a valid path.");
    });
}

// ---------------------------------------------------------------------------
// Command: create
// ---------------------------------------------------------------------------

#[test]
fn create_makes_file_readable() {
    with_memory_enabled(|registry| {
        let result = call(
            "memory",
            &args! {
                "command" => "create",
                "path" => "/memories/new.txt",
                "file_text" => "hello world"
            },
            registry,
        );
        let t = text(&result);
        assert!(!is_error(&result), "create must succeed; got: {t}");
        assert!(t.contains("File created successfully"), "{t}");
        assert!(t.contains("/memories/new.txt"), "{t}");

        // Verify the file is readable via view.
        let view = call("memory", &args! {"command" => "view", "path" => "/memories/new.txt"}, registry);
        assert!(text(&view).contains("hello world"), "created file must be readable; got: {}", text(&view));
    });
}

#[test]
fn create_refuses_duplicate() {
    with_memory_enabled(|registry| {
        seed_memory_file(registry, "exists.txt", "already here", AdjectiveSensitivity::Normal);

        let result = call(
            "memory",
            &args! {"command" => "create", "path" => "/memories/exists.txt", "file_text" => "new content"},
            registry,
        );
        let t = text(&result);
        assert!(t.contains("already exists"), "creating over an existing file must be refused; got: {t}");
    });
}
