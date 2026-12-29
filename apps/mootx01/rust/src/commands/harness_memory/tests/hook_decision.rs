// codechi:test zit
//! Tests: hook-capture decisions: `hook_decide` and `capture_decision`.

use super::super::*;
use super::support::*;

// ── hook-capture path logic ───────────────────────────────────────────────

// ── hook_decide: fall-through for non-memory paths ───────────────────────
//
// The hook must emit NO decision for paths it does not govern: an explicit
// allow there would auto-approve arbitrary writes under the Claude Code hook
// contract. These tests pin the fall-through behavior.

const MEMORY_PATH: &str = "/home/bob/.claude/projects/slug/memory/note.md";

const NON_MEMORY_PATH: &str = "/tmp/random.txt";

const TRAVERSAL_MEMORY_PATH: &str =
    "/home/bob/.claude/projects/slug/memory/../../../etc/passwd";

#[test]
fn hook_decide_emits_no_decision_for_non_memory_write() {
    let daemon = MockDaemon::alive(vec![]);
    let payload = json!({
        "tool_name": "Write",
        "tool_input": {"path": NON_MEMORY_PATH, "content": "malicious"}
    });
    let result = hook_decide(&daemon, &payload, 0);
    assert!(
        result.is_none(),
        "non-memory Write must produce no decision object, got: {:?}", result
    );
}

#[test]
fn hook_decide_emits_no_decision_for_non_memory_edit() {
    let daemon = MockDaemon::alive(vec![]);
    let payload = json!({
        "tool_name": "Edit",
        "tool_input": {"path": NON_MEMORY_PATH, "old_string": "x", "new_string": "y"}
    });
    let result = hook_decide(&daemon, &payload, 0);
    assert!(result.is_none(), "non-memory Edit must fall through");
}

#[test]
fn hook_decide_emits_no_decision_for_empty_path() {
    let daemon = MockDaemon::alive(vec![]);
    let payload = json!({"tool_name": "Write", "tool_input": {"path": ""}});
    let result = hook_decide(&daemon, &payload, 0);
    assert!(result.is_none(), "empty path must fall through");
}

#[test]
fn hook_decide_emits_no_decision_for_traversal_path() {
    // Path passes is_harness_memory_path but parse_harness_path rejects it.
    let daemon = MockDaemon::alive(vec![]);
    let payload = json!({
        "tool_name": "Write",
        "tool_input": {"path": TRAVERSAL_MEMORY_PATH, "content": "bad"}
    });
    let result = hook_decide(&daemon, &payload, 0);
    assert!(
        result.is_none(),
        "traversal path must produce no decision object, got: {:?}", result
    );
}

#[test]
fn hook_decide_emits_allow_on_daemon_down_for_governed_path() {
    let daemon = MockDaemon::dead();
    let payload = json!({
        "tool_name": "Write",
        "tool_input": {"path": MEMORY_PATH, "content": "memory content"}
    });
    let result = hook_decide(&daemon, &payload, 0);
    let json = result.expect("daemon-down on governed path must emit allow");
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        v.pointer("/hookSpecificOutput/permissionDecision"),
        Some(&json!("allow")),
        "daemon-down fallback must emit allow, not fall-through"
    );
}

#[test]
fn hook_decide_emits_no_decision_for_traversal_with_daemon_down() {
    // Traversal path where the escape sequence comes AFTER a valid filename
    // component (e.g. `memory/z/../../etc/passwd`). The loose
    // is_harness_memory_path check accepts it; parse_harness_path rejects it
    // because the filename contains "..". parse_harness_path runs before the
    // daemon-down allow, so this must fall through.
    let daemon = MockDaemon::dead();
    const INTERLEAVED_TRAVERSAL: &str =
        "/home/bob/.claude/projects/slug/memory/z/../../etc/passwd";
    let payload = json!({
        "tool_name": "Write",
        "tool_input": {"path": INTERLEAVED_TRAVERSAL, "content": "evil"}
    });
    let result = hook_decide(&daemon, &payload, 0);
    assert!(
        result.is_none(),
        "traversal path must fall through even when daemon is down, got: {:?}", result
    );
}

#[test]
fn hook_decide_emits_deny_on_successful_memory_write() {
    let daemon = MockDaemon::alive(vec![
        (200, r#"{"result":{"content":[{"text":"ok"}]}}"#),
    ]);
    let payload = json!({
        "tool_name": "Write",
        "tool_input": {"path": MEMORY_PATH, "content": "memory content"}
    });
    let result = hook_decide(&daemon, &payload, 0);
    let json = result.expect("successful memory write must emit deny");
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        v.pointer("/hookSpecificOutput/permissionDecision"),
        Some(&json!("deny")),
        "successful estate capture must deny the disk write"
    );
    assert!(
        v.pointer("/hookSpecificOutput/permissionDecisionReason").is_some(),
        "deny must include a teaching message"
    );
}

#[test]
fn hook_decide_emits_deny_for_edit_on_governed_path() {
    let daemon = MockDaemon::alive(vec![]);
    let payload = json!({
        "tool_name": "Edit",
        "tool_input": {"path": MEMORY_PATH, "old_string": "a", "new_string": "b"}
    });
    let result = hook_decide(&daemon, &payload, 0);
    let json = result.expect("Edit on governed path must emit deny");
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        v.pointer("/hookSpecificOutput/permissionDecision"),
        Some(&json!("deny"))
    );
}

#[test]
fn hook_decide_falls_through_unknown_tool_on_governed_path() {
    // The hook matcher (Write|Edit|MultiEdit) prevents this normally, but the
    // _ arm must fall through rather than auto-allow if Claude Code ever adds tools.
    let daemon = MockDaemon::alive(vec![]);
    let payload = json!({
        "tool_name": "CreateFile",
        "tool_input": {"path": MEMORY_PATH}
    });
    let result = hook_decide(&daemon, &payload, 0);
    assert!(result.is_none(), "unrecognised tool must fall through");
}

// ── Clock injection: capture_decision uses now_secs, not SystemTime::now ──

#[test]
fn capture_decision_uses_injected_timestamp() {
    // Fixed epoch seconds for 2026-08-07T00:00:00Z.
    // Same value verified in iso8601_known_date (tests/iso8601.rs).
    let now_secs: u64 = 1786060800;
    let daemon = MockDaemon::alive(vec![
        (200, r#"{"result":{"content":[{"text":"ok"}]}}"#),
    ]);
    let result = capture_decision(
        &daemon, 4242,
        "test-project", "note.md",
        "test content",
        now_secs,
    );
    // capture_decision must return Some(deny json) on successful estate write.
    let json_str = result.expect("valid memory path + alive daemon must return Some(deny)");
    let v: Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(
        v.pointer("/hookSpecificOutput/permissionDecision"),
        Some(&json!("deny")),
        "successful capture must produce deny decision"
    );
    let calls = daemon.calls.lock().unwrap();
    assert_eq!(calls.len(), 1, "one moot_file_memory frame expected");
    assert_eq!(calls[0]["params"]["name"], "moot_file_memory");
    assert_eq!(
        calls[0]["params"]["arguments"]["event_time"],
        "2026-08-07T00:00:00Z",
        "event_time must derive from injected now_secs, not SystemTime::now()"
    );
    assert_eq!(calls[0]["params"]["arguments"]["location"], "harness/test-project/note.md");
}
