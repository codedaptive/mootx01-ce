//! `opt_integer`: an optional integer argument with a fallback.

use std::collections::BTreeMap;
use crate::dispatch::optional_integer;
use serving_lib::{JSONRPCError, JsonValue};

/// Extract an optional integer argument with a fallback.
pub fn opt_integer(
    args: &BTreeMap<String, JsonValue>,
    key: &str,
    fallback: i64,
) -> Result<i64, JSONRPCError> {
    Ok(optional_integer(args, key)?.unwrap_or(fallback))
}
