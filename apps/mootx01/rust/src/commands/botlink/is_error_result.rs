use serde_json::Value;

/// A tools/call result is an error when `isError` is `Bool(true)` exactly.
/// Absent or `false` both mean success (normative: "isError false or absent").
pub(super) fn is_error_result(result: &Value) -> bool {
    result.get("isError") == Some(&Value::Bool(true))
}
