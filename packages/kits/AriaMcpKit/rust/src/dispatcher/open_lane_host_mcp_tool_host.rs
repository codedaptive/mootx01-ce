use std::collections::BTreeMap;

use serving_lib::{json_value_from_serde_total, JSONRPCError, JsonValue, McpToolHost};

use super::open_lane_host::OpenLaneHost;
use super::schema_version_gate::schema_version_gate;

impl McpToolHost for OpenLaneHost<'_> {
    fn server_name(&self) -> &str {
        &self.0.server_name
    }

    fn server_version(&self) -> &str {
        &self.0.server_version
    }

    fn tools(&self) -> Vec<JsonValue> {
        self.0.tools.as_array().expect("the tool catalog is a JSON array").iter().cloned().map(json_value_from_serde_total).collect()
    }

    fn call(&self, name: &str, arguments: JsonValue, params: &BTreeMap<String, JsonValue>) -> Result<JsonValue, JSONRPCError> {
        schema_version_gate(params)?;
        self.0.tools_call(name, arguments).map(json_value_from_serde_total)
    }
}
