//! `validate_empty`: the argument check of a tool that takes no arguments.

use serving_lib::JSONRPCError;
use serde_json::Value;

use super::invalid_params::invalid_params;

/// Empty arguments: `{}` only (Swift `validateEmpty`).
pub(crate) fn validate_empty(arguments: &Value, tool: &str) -> Result<(), JSONRPCError> {
    let fields = arguments
        .as_object()
        .ok_or_else(|| invalid_params(format!("{tool}: arguments must be an empty object")))?;
    if fields.is_empty() {
        return Ok(());
    }
    let mut keys: Vec<&str> = fields.keys().map(String::as_str).collect();
    keys.sort_unstable();
    Err(invalid_params(format!("{tool}: unexpected argument field(s): {}", keys.join(", "))))
}

#[cfg(test)] #[path = "validate_empty_tests.rs"] mod tests;
