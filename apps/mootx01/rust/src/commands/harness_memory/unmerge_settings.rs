use super::*;

/// Remove Harness Memory Mode settings from `current`.
///
/// Removes our hook entry from `hooks.PreToolUse` (leaving all other entries
/// intact) and removes `autoMemoryEnabled: false` (restores default, which is
/// auto-memory enabled). If `PreToolUse` becomes empty, the key is left as an
/// empty array (clean JSON; callers may prune if desired).
pub fn unmerge_settings(mut current: Value, hook_script_path: &str) -> Value {
    // Remove autoMemoryEnabled if it is currently false (our setting).
    // If the user had set it to false independently, they must re-set it — we
    // cannot distinguish our write from theirs without a separate state file.
    if current
        .get("autoMemoryEnabled")
        .and_then(|v| v.as_bool())
        .map(|b| !b)
        .unwrap_or(false)
    {
        current
            .as_object_mut()
            .unwrap()
            .remove("autoMemoryEnabled");
    }

    // Remove exactly our hook entry, leave others untouched.
    if let Some(arr) = current
        .pointer_mut("/hooks/PreToolUse")
        .and_then(|v| v.as_array_mut())
    {
        arr.retain(|e| !entry_owns_hook(e, hook_script_path));
    }

    current
}
