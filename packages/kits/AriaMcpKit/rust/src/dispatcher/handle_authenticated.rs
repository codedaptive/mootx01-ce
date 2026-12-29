//! `Dispatcher::handle_authenticated`: the authenticated lane's entry point.

use crate::community_handler::AuthenticatedLane;
use serving_lib::{JSONRPCRequest, JSONRPCResponse};

use super::rpc_response::rpc_response;
use super::Dispatcher;

impl Dispatcher {
    /// Handle one parsed inbound message on the authenticated lane. A
    /// notification (no `id` key) is not routed and gets no reply: `None`, as
    /// Swift's `handle` and the interface's "notifications | No response
    /// frame" require. A request with an `id`, `null` included, is
    /// always answered. `tools/list` and `tools/call` reach only the community
    /// handler and the first-party provider, and each call carries `lane`'s
    /// recall policy unchanged. The live sensitivity grant is never read
    /// here. Any other tool name is METHOD_NOT_FOUND; it never falls through
    /// to the public v2 tools.
    pub fn handle_authenticated(&self, request: &JSONRPCRequest, lane: &AuthenticatedLane) -> Option<JSONRPCResponse> {
        let Some(id) = request.id.clone() else { return None };
        Some(rpc_response(id, self.route_authenticated(request, lane)))
    }
}
