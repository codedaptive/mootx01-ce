//! `opt_float`: an optional float argument with a fallback.

use std::collections::BTreeMap;
use crate::dispatch::optional_float;
use serving_lib::{JSONRPCError, JsonValue};

/// Extract an optional float argument with a fallback.
pub fn opt_float(
    args: &BTreeMap<String, JsonValue>,
    key: &str,
    fallback: f64,
) -> Result<f64, JSONRPCError> {
    Ok(optional_float(args, key)?.unwrap_or(fallback))
}
