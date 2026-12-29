use std::collections::BTreeMap;

use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

pub(super) fn schema_version_gate(params: &BTreeMap<String, JsonValue>) -> Result<(), JSONRPCError> {
    match params.get("schema_version").and_then(JsonValue::as_str) {
        Some(version) if !is_schema_version_accepted(version) => Err(JSONRPCError::new(
            JSONRPCErrorCode::INVALID_PARAMS,
            format!("schema_version '{version}' not accepted by this server"),
        )),
        _ => Ok(()),
    }
}

fn is_schema_version_accepted(version: &str) -> bool {
    let parts: Vec<&str> = version.splitn(3, '.').collect();
    parts.len() == 3 && parts[0] == "geniuslocus"
}
