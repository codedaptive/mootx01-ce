use serde_json::Value;

use super::TOOL_ERROR;

/// Result of one botLink operation: the single JSON value for stdout (None =
/// empty stdout, e.g. a notification) plus the process exit code.
pub struct Outcome {
    pub stdout: Option<Value>,
    pub code: u8,
}

impl Outcome {
    pub(super) fn ok(v: Value) -> Self { Outcome { stdout: Some(v), code: 0 } }
    pub(super) fn tool_error(v: Value) -> Self { Outcome { stdout: Some(v), code: TOOL_ERROR } }
    pub(super) fn failure(msg: &str) -> Self {
        Outcome {
            stdout: Some(serde_json::json!({"error": msg, "ok": false})),
            code: 1,
        }
    }
    pub(super) fn usage_error(msg: &str) -> Self {
        Outcome {
            stdout: Some(serde_json::json!({"error": msg, "ok": false})),
            code: 64,
        }
    }
}
