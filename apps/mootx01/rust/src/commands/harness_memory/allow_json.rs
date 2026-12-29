use super::*;

/// JSON string for an explicit allow decision on a governed path.
///
/// Only emitted when the daemon is unreachable or the estate write fails on a
/// memory path the harness governs. Never emitted for non-memory paths or
/// malformed input (those fall through with no output).
pub(super) fn allow_json() -> String {
    serde_json::to_string(&json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "allow"
        }
    })).unwrap_or_default()
}
