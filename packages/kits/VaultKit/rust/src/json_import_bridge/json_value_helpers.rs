//! The JSON value readers the seed-file parsers share, kept as one shared-helper
//! file: `optional_array` and `int_value` (`json_seed_file_parse`), and
//! `string_or_type` (`parse_record`, `parse_tunnel`).

use crate::error::VaultKitError;

use super::err::err;

// MARK: - Small helpers

/// `facts` / `tunnels` are optional sections; when present they must be
/// arrays (a non-array value is a schema violation, not an empty default).
pub(super) fn optional_array<'a>(
    root: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<&'a [serde_json::Value], VaultKitError> {
    match root.get(key) {
        None => Ok(&[]),
        Some(value) => value
            .as_array()
            .map(|a| a.as_slice())
            .ok_or_else(|| err(format!("{key} must be an array when present"))),
    }
}

/// Strict integer extraction:
/// exact-integer doubles (1.0) are accepted, fractional values (1.5) and
/// non-numbers are not. JSON booleans are a distinct type in serde_json,
/// so no boolean guard is needed here.
pub(super) fn int_value(value: &serde_json::Value) -> Option<i64> {
    if let Some(i) = value.as_i64() {
        return Some(i);
    }
    if let Some(f) = value.as_f64() {
        if f.fract() == 0.0 && f >= i64::MIN as f64 && f <= i64::MAX as f64 {
            return Some(f as i64);
        }
    }
    None
}

/// Render an unknown-value diagnostic: the string itself when the value is
/// a string (the common case — a bad label), else its JSON type name.
pub(super) fn string_or_type(value: Option<&serde_json::Value>) -> String {
    match value {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(_)) => "<number>".to_string(),
        Some(serde_json::Value::Array(_)) => "<array>".to_string(),
        Some(serde_json::Value::Object(_)) => "<object>".to_string(),
        Some(serde_json::Value::Bool(_)) => "<unknown>".to_string(),
        Some(serde_json::Value::Null) | None => "<null>".to_string(),
    }
}
