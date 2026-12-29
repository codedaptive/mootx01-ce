use super::*;

/// True when `entry_owns_hook` matches for at least one entry in
/// `settings.hooks.PreToolUse`.
pub(super) fn hook_entry_present(settings: &Value, hook_script_path: &str) -> bool {
    settings
        .pointer("/hooks/PreToolUse")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().any(|e| entry_owns_hook(e, hook_script_path)))
        .unwrap_or(false)
}
