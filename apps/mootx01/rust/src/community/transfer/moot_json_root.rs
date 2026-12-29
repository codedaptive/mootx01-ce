//! `moot_json_root`: the top-level object of a MOOT JSON seed file.

use serde_json::{Map, Value};

/// The top-level object when `data` is JSON, an object, and its
/// `format_version` is the integer 1; else `None`. Records are not looked at.
/// `detect_format` and `classify_import_file` share this rule, as Swift's
/// `detectFormat` and `classifyImportFile` share their `format_version` guard.
pub(super) fn moot_json_root(data: &[u8]) -> Option<Map<String, Value>> {
    match serde_json::from_slice(data).ok()? {
        Value::Object(root) if root.get("format_version").and_then(Value::as_i64) == Some(1) => Some(root),
        _ => None,
    }
}

#[cfg(test)] #[path = "moot_json_root_tests.rs"] mod tests;
