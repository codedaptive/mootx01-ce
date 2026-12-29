use super::*;

/// JSON string for an explicit deny decision on a governed path.
///
/// Only emitted for Write calls that the estate successfully captured, and for
/// Edit/MultiEdit calls on governed paths (nothing on disk to edit). Never
/// emitted for non-memory paths — those fall through with no output.
pub(super) fn deny_json(reason: String) -> String {
    serde_json::to_string(&json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason
        }
    })).unwrap_or_default()
}
