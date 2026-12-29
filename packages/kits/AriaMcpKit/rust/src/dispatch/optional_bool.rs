//! `optional_bool`: an optional boolean argument.

use std::collections::BTreeMap;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

/// Extract an optional boolean argument. Absent means `None`; present null or
/// wrong type is invalidParams.
pub fn optional_bool(
    args: &BTreeMap<String, JsonValue>,
    key: &str,
) -> Result<Option<bool>, JSONRPCError> {
    match args.get(key) {
        None => Ok(None),
        Some(JsonValue::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(JSONRPCError::new(
            JSONRPCErrorCode::INVALID_PARAMS,
            format!("{key} must be a boolean; omit it to use the default"),
        )),
    }
}
