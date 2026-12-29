use super::*;

/// Merge Harness Memory Mode settings into `current`.
///
/// Sets `autoMemoryEnabled: false` and appends our PreToolUse hook entry
/// (idempotent — re-running when already enabled is a no-op).
pub fn merge_settings(mut current: Value, hook_script_path: &str) -> Value {
    // Set auto-memory to false. The key is "autoMemoryEnabled" (the env
    // alternative is CLAUDE_CODE_DISABLE_AUTO_MEMORY=1).
    current["autoMemoryEnabled"] = json!(false);

    // Ensure hooks.PreToolUse exists as an array.
    let hooks_obj = current
        .as_object_mut()
        .expect("settings must be a JSON object");
    let hooks = hooks_obj
        .entry("hooks")
        .or_insert_with(|| json!({}));
    let pre_tool_use = hooks
        .as_object_mut()
        .expect("hooks must be an object")
        .entry("PreToolUse")
        .or_insert_with(|| json!([]));
    let arr = pre_tool_use
        .as_array_mut()
        .expect("hooks.PreToolUse must be an array");

    // Idempotent: only add if our entry is absent.
    if !arr.iter().any(|e| entry_owns_hook(e, hook_script_path)) {
        arr.push(json!({
            // Matcher is a pipe-separated tool name string (Claude Code PreToolUse shape).
            "matcher": "Write|Edit|MultiEdit",
            "hooks": [{
                "type": "command",
                // Full absolute path: identifiable as ours by the .mootx01/hooks/ prefix.
                // No "args" key.
                "command": hook_script_path
            }]
        }));
    }

    current
}
