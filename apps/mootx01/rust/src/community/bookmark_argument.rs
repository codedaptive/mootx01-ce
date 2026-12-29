//! `bookmark_argument`: the `bookmark` field of a tool's argument object, as
//! the transfer and Obsidian tools read it (Swift `CommunityContractDispatch`'s
//! bookmark guards).

use serving_lib::JSONRPCError;
use serde_json::{Map, Value};

use super::contract::invalid_params;
use super::decode_base64;

/// The bookmark bytes: a non-empty string that decodes as strict base64.
pub(crate) fn bookmark_argument(fields: &Map<String, Value>, tool: &str) -> Result<Vec<u8>, JSONRPCError> {
    match fields.get("bookmark") {
        Some(Value::String(encoded)) if !encoded.is_empty() => decode_base64(encoded),
        _ => None,
    }
    .ok_or_else(|| invalid_params(format!("{tool}: 'bookmark' must be a non-empty base64-encoded string")))
}

#[cfg(test)] #[path = "bookmark_argument_tests.rs"] mod tests;
