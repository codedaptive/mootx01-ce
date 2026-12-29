use std::collections::BTreeMap;

use serving_lib::{json_value_from_serde_total, JSONRPCError, JsonValue, McpToolHost};

use super::authenticated_lane_host::AuthenticatedLaneHost;

impl McpToolHost for AuthenticatedLaneHost<'_> {
    fn server_name(&self) -> &str {
        &self.dispatcher.server_name
    }

    fn server_version(&self) -> &str {
        &self.dispatcher.server_version
    }

    fn extra_server_info(&self) -> BTreeMap<String, JsonValue> {
        BTreeMap::from([(
            "first_party_provider".to_owned(),
            json_value_from_serde_total(crate::first_party_provider::discovery()),
        )])
    }

    fn tools(&self) -> Vec<JsonValue> {
        let community = self.dispatcher.community_handler.iter().flat_map(|handler| handler.community_tool_list());
        crate::first_party_provider::tool_list().into_iter().chain(community).map(json_value_from_serde_total).collect()
    }

    fn call(&self, name: &str, arguments: JsonValue, params: &BTreeMap<String, JsonValue>) -> Result<JsonValue, JSONRPCError> {
        self.dispatcher.authenticated_tool(name, arguments, params, self.lane).map(json_value_from_serde_total)
    }
}
