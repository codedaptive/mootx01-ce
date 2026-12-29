use std::collections::BTreeMap;

use crate::frames::{JSONRPCError, JSONRPCErrorCode, JsonValue};

use super::mcp_tool_host::McpToolHost;

pub fn tools_call(host: &dyn McpToolHost, params: Option<&JsonValue>) -> Result<JsonValue, JSONRPCError> {
    let missing_name =
        || JSONRPCError::new(JSONRPCErrorCode::INVALID_PARAMS, "tools/call requires a 'name' parameter");
    let object = params.and_then(JsonValue::as_object).ok_or_else(missing_name)?;
    let name = object.get("name").and_then(JsonValue::as_str).ok_or_else(missing_name)?;
    let arguments = object.get("arguments").cloned().unwrap_or_else(|| JsonValue::Object(BTreeMap::new()));
    host.call(name, arguments, object)
}
