//! `wire_uuids`: the UUID arguments of a tool whose argument object holds
//! only those fields.

use serving_lib::JSONRPCError;
use serde_json::Value;
use uuid::Uuid;

use super::contract::{invalid_params, parse_wire_uuid};
use super::known_fields::known_fields;

/// The UUID of each of `fields`, the argument object's only keys, checked in
/// the order given: the first missing or misshapen one is named.
pub(crate) fn wire_uuids<const N: usize>(
    arguments: &Value,
    tool: &str,
    fields: [&str; N],
) -> Result<[Uuid; N], JSONRPCError> {
    let values = known_fields(arguments, tool, &fields)?;
    let mut ids = [Uuid::nil(); N];
    for (id, field) in ids.iter_mut().zip(fields) {
        *id = values
            .get(field)
            .and_then(Value::as_str)
            .and_then(parse_wire_uuid)
            .ok_or_else(|| invalid_params(format!("{tool}: '{field}' must be a valid UUID string")))?;
    }
    Ok(ids)
}

#[cfg(test)] #[path = "wire_uuids_tests.rs"] mod tests;
