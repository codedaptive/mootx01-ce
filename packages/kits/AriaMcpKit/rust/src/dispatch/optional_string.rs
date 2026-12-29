//! `optional_string`: an optional string argument.

use std::collections::BTreeMap;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

/// Extract an optional string argument. Absent means `None`; present null or
/// wrong type is invalidParams so clients cannot accidentally ask the server to
/// guess which default they intended.
pub fn optional_string<'a>(
    args: &'a BTreeMap<String, JsonValue>,
    key: &str,
) -> Result<Option<&'a str>, JSONRPCError> {
    match args.get(key) {
        None => Ok(None),
        Some(JsonValue::String(value)) => Ok(Some(value.as_str())),
        Some(_) => Err(JSONRPCError::new(
            JSONRPCErrorCode::INVALID_PARAMS,
            format!("{key} must be a string; omit it to use the default"),
        )),
    }
}
