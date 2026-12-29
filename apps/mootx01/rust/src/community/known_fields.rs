//! `known_fields`: a tool's argument object, refusing any key the tool does
//! not take.

use serving_lib::JSONRPCError;
use serde_json::{Map, Value};

use super::contract::invalid_params;

/// The argument object, refusing a non-object and any key outside `known`.
/// With several unknown keys the first in byte order is named (Swift names
/// whichever its dictionary yields first).
pub(crate) fn known_fields<'a>(
    arguments: &'a Value,
    tool: &str,
    known: &[&str],
) -> Result<&'a Map<String, Value>, JSONRPCError> {
    let fields = arguments
        .as_object()
        .ok_or_else(|| invalid_params(format!("{tool}: arguments must be an object")))?;
    if let Some(unknown) = fields.keys().filter(|key| !known.contains(&key.as_str())).min() {
        return Err(invalid_params(format!("{tool}: unknown argument field '{unknown}'")));
    }
    Ok(fields)
}

#[cfg(test)] #[path = "known_fields_tests.rs"] mod tests;
