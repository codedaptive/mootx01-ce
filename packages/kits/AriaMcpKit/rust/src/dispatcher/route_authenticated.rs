//! `Dispatcher::route_authenticated`: the authenticated lane's method router.

use crate::community_handler::AuthenticatedLane;
use crate::dispatch::wall_now;
use serving_lib::{initialize, to_sj, tools_list, JSONRPCError, JSONRPCRequest};

use super::authenticated_lane_host::AuthenticatedLaneHost;
use super::holding_foreground_gate::holding_foreground_gate;
use super::Dispatcher;

impl Dispatcher {
    pub(super) fn route_authenticated(
        &self, request: &JSONRPCRequest, lane: &AuthenticatedLane,
    ) -> Result<serde_json::Value, JSONRPCError> {
        let params = request.params.as_ref();
        holding_foreground_gate(&self.foreground_gate, &request.method, params, wall_now, || {
            let host = AuthenticatedLaneHost { dispatcher: self, lane };
            match request.method.as_str() {
                "initialize" => Ok(to_sj(initialize(&host, params))),
                "tools/list" => Ok(to_sj(tools_list(&host))),
                "tools/call" => self.authenticated_tools_call(params, lane),
                _ => self.route_protocol(request),
            }
        })
    }
}
