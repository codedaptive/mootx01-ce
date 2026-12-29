//! `text_argument`: a non-empty string field of a tool's argument object, as
//! the transfer and Obsidian tools read it (Swift `CommunityContractDispatch`'s
//! string guards).

use serving_lib::JSONRPCError;
use serde_json::{Map, Value};

use super::contract::invalid_params;

/// The value of `field`, a non-empty string, kept as sent (not trimmed).
pub(crate) fn text_argument(fields: &Map<String, Value>, tool: &str, field: &str) -> Result<String, JSONRPCError> {
    match fields.get(field) {
        Some(Value::String(value)) if !value.is_empty() => Ok(value.clone()),
        _ => Err(invalid_params(format!("{tool}: '{field}' must be a non-empty string"))),
    }
}

#[cfg(test)] #[path = "text_argument_tests.rs"] mod tests;
