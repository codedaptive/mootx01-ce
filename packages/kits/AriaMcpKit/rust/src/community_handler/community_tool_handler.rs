//! The hook a community host hands the dispatcher for its tools.

use std::sync::{Arc, Mutex};

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use serving_lib::JSONRPCError;

use super::FirstPartyRecallPolicy;

/// Tools a community host contributes to the authenticated lane.
pub trait CommunityToolHandler: Send + Sync {
    /// The estate the runtime opened and serves: the default estate's
    /// coordinator and handle (S-531 item 2). `runtime::run_mounted_with`
    /// calls it once, before it builds the dispatcher, and never for a mount,
    /// so a handler that needs the estate reaches it here and never opens it
    /// a second time. The default does nothing.
    fn attach_estate(&self, _coordinator: Arc<Mutex<EstateCoordinator>>, _handle: EstateHandle) {}
    /// True when `name` is a community tool this handler owns.
    fn is_community_tool(&self, name: &str) -> bool;
    fn community_tool_list(&self) -> Vec<serde_json::Value>;
    /// Dispatch one community tool call. `recall_policy` is the lane's policy,
    /// never read from the request arguments; a handler that reads or
    /// tombstones records keeps to it.
    fn dispatch(
        &self,
        name: &str,
        arguments: &serde_json::Value,
        recall_policy: FirstPartyRecallPolicy,
    ) -> Result<serde_json::Value, JSONRPCError>;
}
