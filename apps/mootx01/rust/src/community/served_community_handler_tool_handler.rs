//! `CommunityToolHandler` for `ServedCommunityHandler`: AriaMcpKit's runtime
//! attaches its served estate through `attach_estate`, which builds the
//! `CommunityDispatch`. The manager lane (manager_lane_run.rs) dispatches the
//! community tools through the runtime's dispatcher.

use std::sync::{Arc, Mutex};

use aria_mcp::community_handler::{CommunityToolHandler, FirstPartyRecallPolicy};
use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use serde_json::Value;

use crate::community::contract::{CommunityDispatch, TOOL_PREFIX};
use crate::community::served_community_handler::ServedCommunityHandler;

impl CommunityToolHandler for ServedCommunityHandler {
    fn attach_estate(&self, coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle) {
        self.attach(coordinator, handle);
    }

    /// The contract's namespace, attached or not: it does not wait on the
    /// dispatch.
    fn is_community_tool(&self, name: &str) -> bool {
        name.starts_with(TOOL_PREFIX)
    }

    /// The attached dispatch's tools; none before the estate is attached.
    fn community_tool_list(&self) -> Vec<Value> {
        self.attached().map_or_else(Vec::new, <CommunityDispatch as CommunityToolHandler>::community_tool_list)
    }

    /// The attached dispatch's answer. Before the estate is attached, an
    /// internal error: the runtime attaches before any lane serves, so a call
    /// reaches that arm only out of order.
    fn dispatch(&self, name: &str, arguments: &Value, recall_policy: FirstPartyRecallPolicy) -> Result<Value, JSONRPCError> {
        match self.attached() {
            Some(dispatch) => {
                <CommunityDispatch as CommunityToolHandler>::dispatch(dispatch, name, arguments, recall_policy)
            }
            None => Err(JSONRPCError::new(JSONRPCErrorCode::INTERNAL_ERROR, "community estate not attached")),
        }
    }
}

#[cfg(test)]
#[path = "served_community_handler_tool_handler_tests.rs"]
mod tests;
