use serde_json::Value;

/// Parse a `--args` JSON string into a JSON object. Returns None when the
/// string is malformed or not a JSON object (array/scalar inputs also return
/// None). The caller exits 64 on None — usage error, validated BEFORE any
/// transport is resolved.
pub(super) fn parse_args_json(s: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(s).ok()?;
    if v.is_object() { Some(v) } else { None }
}
