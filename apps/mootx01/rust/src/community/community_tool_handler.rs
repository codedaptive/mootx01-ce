//! `CommunityToolHandler` for `CommunityDispatch`: AriaMcpKit's authenticated
//! dispatcher lists and routes the community tools through it (Swift
//! `CommunityContractDispatch: CommunityToolHandler`).

use aria_mcp::community_handler::{CommunityToolHandler, FirstPartyRecallPolicy};
use serving_lib::JSONRPCError;
use serde_json::{json, Value};

use crate::community::contract::CommunityDispatch;
use crate::community::review::CommunityReviewUnlock;

impl CommunityToolHandler for CommunityDispatch {
    fn is_community_tool(&self, name: &str) -> bool {
        CommunityDispatch::is_community_tool(self, name)
    }

    /// Each tool spec in `tool_specs` order, with the keys of a Rust
    /// `tools/list` entry (AriaMcpKit v2/catalog.rs); the community tools
    /// carry no annotations.
    fn community_tool_list(&self) -> Vec<Value> {
        self.tool_specs()
            .into_iter()
            .map(|spec| {
                json!({
                    "name": spec.name,
                    "description": spec.description,
                    "inputSchema": spec.input_schema,
                    "outputSchema": spec.output_schema,
                })
            })
            .collect()
    }

    /// The inherent dispatch under the unlock the recall policy grants.
    fn dispatch(&self, name: &str, arguments: &Value, recall_policy: FirstPartyRecallPolicy) -> Result<Value, JSONRPCError> {
        CommunityDispatch::dispatch(self, name, arguments, &CommunityReviewUnlock::from(recall_policy))
    }
}

#[cfg(test)]
#[path = "community_tool_handler_tests.rs"]
mod tests;
