use super::*;

/// True when this `hooks.PreToolUse` entry belongs to our harness hook script.
///
/// Checks ALL hooks in the group, not just the first: a multi-command group
/// that contains our command path is still "ours" and must be removed on disable.
pub(super) fn entry_owns_hook(entry: &Value, hook_script_path: &str) -> bool {
    entry
        .get("hooks")
        .and_then(|h| h.as_array())
        .map(|arr| {
            arr.iter().any(|h| {
                h.get("command")
                    .and_then(|c| c.as_str())
                    .map(|c| c == hook_script_path)
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}
