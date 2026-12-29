//! `ManagerLaneScope`: what the manager lane serves, the calls moot-mgr
//! makes and nothing else.

use serde_json::Value;

/// The lane's admitted JSON-RPC calls and GET paths.
pub struct ManagerLaneScope;

impl ManagerLaneScope {
    /// Community tools the lane never serves.
    pub const EXCLUDED_COMMUNITY_TOOLS: [&'static str; 2] = ["moot_community_capture_choices", "moot_community_capture"];
    /// Provider tools the lane serves.
    pub const PROVIDER_TOOLS: [&'static str; 6] = [
        "moot_memory_search",
        "moot_lens_contradiction",
        "moot_fact_search",
        "moot_review_tunnel",
        "moot_review_fact",
        "moot_connection_proposals",
    ];
    /// The authenticated GET routes.
    pub const GET_PATHS: [&'static str; 2] = ["/api/lattice", "/api/admin/estates"];
    /// The JSON-RPC method that lists the estates the daemon hosts.
    pub const HOSTED_ESTATES_METHOD: &'static str = "mootx01/host/hosted-estates";

    /// True for `ping`, the hosted-estates method, and a `tools/call` naming
    /// a community tool outside `EXCLUDED_COMMUNITY_TOOLS` or a tool in
    /// `PROVIDER_TOOLS`. False for everything else, `initialize`,
    /// `tools/list` and a `tools/call` with no name included. `request` is a
    /// JSON-RPC request object; `is_community_tool` says whether a name is one
    /// of the daemon's community tools.
    pub fn admits(request: &Value, is_community_tool: impl Fn(&str) -> bool) -> bool {
        match request.get("method").and_then(Value::as_str) {
            Some("ping") => true,
            Some(method) if method == Self::HOSTED_ESTATES_METHOD => true,
            Some("tools/call") => {
                let Some(name) = request.get("params").and_then(|params| params.get("name")).and_then(Value::as_str) else {
                    return false;
                };
                Self::PROVIDER_TOOLS.contains(&name)
                    || (is_community_tool(name) && !Self::EXCLUDED_COMMUNITY_TOOLS.contains(&name))
            }
            _ => false,
        }
    }
}

#[cfg(test)] #[path = "manager_lane_scope_tests.rs"] mod tests;
