//! `optional_integer`: an optional integer argument.

use std::collections::BTreeMap;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

/// Extract an optional integer argument. Absent means `None`; present null or
/// wrong type is invalidParams.
pub fn optional_integer(
    args: &BTreeMap<String, JsonValue>,
    key: &str,
) -> Result<Option<i64>, JSONRPCError> {
    match args.get(key) {
        None => Ok(None),
        Some(value) => value.as_i64().map(Some).ok_or_else(|| {
            JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                format!("{key} must be an integer; omit it to use the default"),
            )
        }),
    }
}
