//! `FakeHandler`: a `CommunityToolHandler` with two community tools that records
//! every dispatch it receives.

use std::sync::Mutex;

use aria_mcp::{
    community_handler::{CommunityToolHandler, FirstPartyRecallPolicy},
};
use serving_lib::JSONRPCError;
use serde_json::{json, Value};

#[derive(Default)]
pub(super) struct FakeHandler {
    pub(super) calls: Mutex<Vec<(String, Value, FirstPartyRecallPolicy)>>,
}

impl CommunityToolHandler for FakeHandler {
    fn is_community_tool(&self, name: &str) -> bool {
        name == "moot_community_probe" || name == "moot_community_other"
    }

    fn community_tool_list(&self) -> Vec<Value> {
        vec![
            json!({"name": "moot_community_probe", "description": "Probe", "inputSchema": {"type": "object"}}),
            json!({"name": "moot_community_other", "description": "Other", "inputSchema": {"type": "object"}, "outputSchema": {"type": "object"}, "annotations": {"readOnlyHint": true}}),
        ]
    }

    fn dispatch(&self, name: &str, arguments: &Value, policy: FirstPartyRecallPolicy) -> Result<Value, JSONRPCError> {
        self.calls.lock().unwrap().push((name.to_owned(), arguments.clone(), policy));
        Ok(json!({"content": [{"type": "text", "text": "community response"}]}))
    }
}
