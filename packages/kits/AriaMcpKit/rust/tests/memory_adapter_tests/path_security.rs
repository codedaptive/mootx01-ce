// codechi:test rit
//! The path security gate and the path guard vectors on the direct adapter seam.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use aria_mcp::memory_adapter::dispatch_memory;

use super::support::{create_file, text, view_text, with_memory_enabled, NOW_MS};

// ---------------------------------------------------------------------------
// Path security gate
// ---------------------------------------------------------------------------

#[test]
fn traversal_in_path_is_rejected() {
    with_memory_enabled(|registry| {
        // `..` traversal must be caught by validate_path, returning an INVALID_PARAMS
        // JSON-RPC error (not an isError tool result).
        let err = dispatch_memory(
            &args! {"command" => "view", "path" => "/memories/../etc/passwd"},
            registry,
            true,
            NOW_MS,
        );
        assert!(
            err.is_err(),
            "path traversal must return a transport-level INVALID_PARAMS error, not a tool result"
        );
    });
}

#[test]
fn path_not_under_memories_is_rejected() {
    with_memory_enabled(|registry| {
        let err = dispatch_memory(
            &args! {"command" => "view", "path" => "/etc/passwd"},
            registry,
            true,
            NOW_MS,
        );
        assert!(err.is_err(), "/etc/passwd must produce INVALID_PARAMS; got: {err:?}");
    });
}

#[test]
fn unicode_immediately_after_memories_root_is_rejected_without_panicking() {
    with_memory_enabled(|registry| {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            dispatch_memory(
                &args! {"command" => "view", "path" => "/memoriesé"},
                registry,
                true,
                NOW_MS,
            )
        }));
        let result = outcome.expect("malformed Unicode path must not panic");
        let error = result.expect_err("path without the /memories/ boundary must be rejected");
        assert_eq!(error.code, serving_lib::JSONRPCErrorCode::INVALID_PARAMS);
    });
}

// --- Path guard ---

#[test]
fn view_path_guard() {
    // (path, refused, expected): a refused path expects INVALID_PARAMS with
    // exactly `expected`; an admitted path expects reply text starting with it.
    let cases: &[(&str, bool, &str)] = &[
        ("/memories", false, "Here're the files and directories up to 2 levels deep in /memories, excluding"),
        ("/memories/", false, "Here're the files and directories up to 2 levels deep in /memories/, excluding"),
        ("/memories/a.txt", false, "The path /memories/a.txt does not exist."),
        ("/memories/sub/a.txt", false, "The path /memories/sub/a.txt does not exist."),
        ("/memories/a.b/c", false, "The path /memories/a.b/c does not exist."),
        ("/memories2/x", true, "Path must start with /memories: /memories2/x"),
        ("/memoriesx", true, "Path must start with /memories: /memoriesx"),
        ("/memories/.hidden", true, "Hidden path components not allowed: /memories/.hidden"),
        ("/memories/sub/.git/x", true, "Hidden path components not allowed: /memories/sub/.git/x"),
        ("/memories/./x", true, "Hidden path components not allowed: /memories/./x"),
    ];
    with_memory_enabled(|registry| {
        let mut failures = Vec::new();
        for (path, refused, expected) in cases {
            let outcome = dispatch_memory(&args! {"command" => "view", "path" => *path}, registry, true, NOW_MS);
            match (refused, outcome) {
                (true, Err(e)) => {
                    if e.code != serving_lib::JSONRPCErrorCode::INVALID_PARAMS || e.message != *expected {
                        failures.push(format!("{path}: got {:?} {:?}", e.code, e.message));
                    }
                }
                (true, Ok(r)) => failures.push(format!("{path}: must be refused; got reply {:?}", text(&r))),
                (false, Ok(r)) => {
                    if !text(&r).starts_with(expected) {
                        failures.push(format!("{path}: must be admitted; got {:?}", text(&r)));
                    }
                }
                (false, Err(e)) => failures.push(format!("{path}: must be admitted; got error {:?}", e.message)),
            }
        }
        assert!(failures.is_empty(), "path guard vectors failed:\n{}", failures.join("\n"));
    });
}

#[test]
fn rename_into_hidden_component_is_refused() {
    with_memory_enabled(|registry| {
        create_file(registry, "/memories/src.txt", "rename body");
        let e = dispatch_memory(
            &args! {"command" => "rename", "old_path" => "/memories/src.txt", "new_path" => "/memories/.x"},
            registry, true, NOW_MS,
        ).expect_err("a hidden rename destination must be refused");
        assert_eq!(e.code, serving_lib::JSONRPCErrorCode::INVALID_PARAMS);
        assert_eq!(e.message, "Hidden path components not allowed: /memories/.x");
        assert_eq!(view_text(registry, "/memories/src.txt"),
            "Here's the content of /memories/src.txt with line numbers:\n     1\trename body");
    });
}

#[test]
fn rename_from_hidden_component_is_refused() {
    with_memory_enabled(|registry| {
        let e = dispatch_memory(
            &args! {"command" => "rename", "old_path" => "/memories/.x", "new_path" => "/memories/y.txt"},
            registry, true, NOW_MS,
        ).expect_err("a hidden rename source must be refused");
        assert_eq!(e.code, serving_lib::JSONRPCErrorCode::INVALID_PARAMS);
        assert_eq!(e.message, "Hidden path components not allowed: /memories/.x");
    });
}
