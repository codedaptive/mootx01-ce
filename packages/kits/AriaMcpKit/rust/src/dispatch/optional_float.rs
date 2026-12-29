//! `optional_float`: an optional float argument.

use std::collections::BTreeMap;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

/// Extract an optional float argument. Absent means `None`; present null or
/// wrong type is invalidParams.
pub fn optional_float(
    args: &BTreeMap<String, JsonValue>,
    key: &str,
) -> Result<Option<f64>, JSONRPCError> {
    match args.get(key) {
        None => Ok(None),
        Some(value) => value.as_f64().map(Some).ok_or_else(|| {
            JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                format!("{key} must be a number; omit it to use the default"),
            )
        }),
    }
}
