//! Shared setup for the semantic lanes tests: the success check and the
//! per-test SQLite estate path.

pub(super) use crate::temp_sqlite_path::temp_sqlite_path;

pub(super) fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}
