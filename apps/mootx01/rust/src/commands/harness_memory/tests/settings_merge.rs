// codechi:test rit
use super::super::*;
use super::support::*;

#[test]
fn merge_settings_adds_auto_memory_and_hook() {
    let current = json!({ "other": 42 });
    let merged = merge_settings(current, HOOK_PATH);
    assert_eq!(merged["autoMemoryEnabled"], json!(false));
    let hooks = merged.pointer("/hooks/PreToolUse").unwrap().as_array().unwrap();
    assert_eq!(hooks.len(), 1);
    assert!(entry_owns_hook(&hooks[0], HOOK_PATH));
    // Existing key is preserved.
    assert_eq!(merged["other"], json!(42));
}

#[test]
fn merge_settings_is_idempotent() {
    let current = json!({});
    let once = merge_settings(current, HOOK_PATH);
    let twice = merge_settings(once.clone(), HOOK_PATH);
    // Hook entry count must not double.
    let hooks_once = once.pointer("/hooks/PreToolUse").unwrap().as_array().unwrap().len();
    let hooks_twice = twice.pointer("/hooks/PreToolUse").unwrap().as_array().unwrap().len();
    assert_eq!(hooks_once, hooks_twice);
    assert_eq!(hooks_once, 1);
}

#[test]
fn merge_settings_preserves_existing_hooks() {
    let current = json!({
        "hooks": {
            "PreToolUse": [{
                "matcher": "SomeTool",
                "hooks": [{"type": "command", "command": "/other/hook.sh"}]
            }]
        }
    });
    let merged = merge_settings(current, HOOK_PATH);
    let hooks = merged.pointer("/hooks/PreToolUse").unwrap().as_array().unwrap();
    assert_eq!(hooks.len(), 2);
    // The pre-existing hook is still there.
    assert!(!entry_owns_hook(&hooks[0], HOOK_PATH));
    assert!(entry_owns_hook(&hooks[1], HOOK_PATH));
}

#[test]
fn unmerge_settings_removes_only_our_hook() {
    let current = json!({
        "autoMemoryEnabled": false,
        "hooks": {
            "PreToolUse": [
                {
                    "matcher": "SomeTool",
                    "hooks": [{"type": "command", "command": "/other/hook.sh"}]
                },
                {
                    "matcher": "Write|Edit|MultiEdit",
                    "hooks": [{"type": "command", "command": HOOK_PATH, "args": []}]
                }
            ]
        },
        "someOther": "value"
    });
    let unmerged = unmerge_settings(current, HOOK_PATH);
    // autoMemoryEnabled is removed (we set it to false — restore to absent).
    assert!(unmerged.get("autoMemoryEnabled").is_none());
    // Our hook entry is gone; the other hook entry remains.
    let hooks = unmerged.pointer("/hooks/PreToolUse").unwrap().as_array().unwrap();
    assert_eq!(hooks.len(), 1);
    assert!(!entry_owns_hook(&hooks[0], HOOK_PATH));
    // Other key is untouched.
    assert_eq!(unmerged["someOther"], json!("value"));
}

#[test]
fn unmerge_settings_when_not_enabled_is_noop() {
    let current = json!({ "someKey": true });
    let unmerged = unmerge_settings(current.clone(), HOOK_PATH);
    // No hook to remove, no autoMemoryEnabled to touch.
    assert_eq!(unmerged, current);
}

#[test]
fn unmerge_settings_auto_memory_values() {
    let rows = [
        ("true is kept", json!({ "autoMemoryEnabled": true }), json!({ "autoMemoryEnabled": true })),
        ("false is removed", json!({ "autoMemoryEnabled": false }), json!({})),
        ("number 0 is kept", json!({ "autoMemoryEnabled": 0 }), json!({ "autoMemoryEnabled": 0 })),
    ];
    for (label, current, expected) in rows {
        assert_eq!(unmerge_settings(current, HOOK_PATH), expected, "row {label}");
    }
}

#[test]
fn round_trip_enable_disable_restores_semantic_equality() {
    // Start with a settings object that has existing hooks.
    let original = json!({
        "someFeature": true,
        "hooks": {
            "PreToolUse": [{
                "matcher": "OtherTool",
                "hooks": [{"type": "command", "command": "/other.sh"}]
            }]
        }
    });
    let enabled = merge_settings(original.clone(), HOOK_PATH);
    let disabled = unmerge_settings(enabled, HOOK_PATH);
    // After round-trip: original keys preserved, our additions gone.
    assert_eq!(disabled["someFeature"], json!(true));
    let hooks = disabled.pointer("/hooks/PreToolUse").unwrap().as_array().unwrap();
    assert_eq!(hooks.len(), 1);
    assert!(!entry_owns_hook(&hooks[0], HOOK_PATH));
    assert!(disabled.get("autoMemoryEnabled").is_none());
}

#[test]
fn read_settings_strips_leading_bom() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    fs::write(&path, b"\xEF\xBB\xBF{\"autoMemoryEnabled\":false}").unwrap();

    assert_eq!(read_settings(&path), Ok(json!({ "autoMemoryEnabled": false })));
}
