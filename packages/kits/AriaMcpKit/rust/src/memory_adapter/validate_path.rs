//! `validate_path`, the path guard every adapter command runs on its path arguments.

use super::adapter_paths::MEMORIES_ROOT;
use serving_lib::{JSONRPCError, JsonValue};
use crate::v2::codec::{invalid_scalar, missing, V2InvalidArgument};
use std::collections::BTreeMap;

/// The path guard. Check 1 words an absent or non-string
/// argument as the shared decoder does; checks 2 to 5 carry the shared
/// `invalid_argument` data with no correction.
pub(super) fn validate_path<'a>(args: &'a BTreeMap<String, JsonValue>, key: &str) -> Result<&'a str, JSONRPCError> {
    let path = match args.get(key) {
        None => return Err(missing(key).into_jsonrpc_error()),
        Some(JsonValue::String(path)) => path.as_str(),
        Some(_) => return Err(invalid_scalar(key, "string").into_jsonrpc_error()),
    };
    let refuse = |message: String| Err(V2InvalidArgument::new(key, message).into_jsonrpc_error());
    let lowered = path.to_lowercase();
    if lowered.contains("%2e") || lowered.contains("%2f") {
        return refuse(format!("URL-encoded traversal in path: {path}"));
    }
    if path.contains("..") {
        return refuse(format!("Path traversal detected: {path}"));
    }
    if path != MEMORIES_ROOT && !path.starts_with(&format!("{MEMORIES_ROOT}/")) {
        return refuse(format!("Path must start with {MEMORIES_ROOT}: {path}"));
    }
    // A segment that begins with "." (".hidden", ".git", ".") is refused: the
    // adapter serves no hidden items, and "." would alias its parent.
    if path.split('/').any(|segment| segment.starts_with('.')) {
        return refuse(format!("Hidden path components not allowed: {path}"));
    }
    Ok(path)
}
