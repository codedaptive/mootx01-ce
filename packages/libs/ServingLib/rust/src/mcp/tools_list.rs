use std::collections::BTreeMap;

use crate::frames::JsonValue;

use super::mcp_tool_host::McpToolHost;

pub fn tools_list(host: &dyn McpToolHost) -> JsonValue {
    JsonValue::Object(BTreeMap::from([("tools".to_owned(), JsonValue::Array(host.tools()))]))
}
