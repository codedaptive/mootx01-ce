//! `Dispatcher`'s open-lane entry point and method routers: `handle`, its
//! `route`, and `route_protocol`, the methods both lanes answer alike.

use serving_lib::{
    initialize, to_sj, tools_call, tools_list, JSONRPCError, JSONRPCErrorCode, JSONRPCRequest, JSONRPCResponse, JsonValue,
};

use crate::dispatch::wall_now;

use super::holding_foreground_gate::holding_foreground_gate;
use super::open_lane_host::OpenLaneHost;
use super::rpc_response::rpc_response;
use super::Dispatcher;

impl Dispatcher {
    pub fn handle(&self, request: &JSONRPCRequest) -> JSONRPCResponse {
        rpc_response(request.id.clone().unwrap_or(JsonValue::Null), self.route(request))
    }

    fn route(&self, request: &JSONRPCRequest) -> Result<serde_json::Value, JSONRPCError> {
        let params = request.params.as_ref();
        holding_foreground_gate(&self.foreground_gate, &request.method, params, wall_now, || {
            let host = OpenLaneHost(self);
            match request.method.as_str() {
                "initialize" => Ok(to_sj(initialize(&host, params))),
                "tools/list" => Ok(to_sj(tools_list(&host))),
                "tools/call" => tools_call(&host, params).map(to_sj),
                _ => self.route_protocol(request),
            }
        })
    }

    /// The methods both lanes answer alike, and METHOD_NOT_FOUND for the rest.
    pub(super) fn route_protocol(&self, request: &JSONRPCRequest) -> Result<serde_json::Value, JSONRPCError> {
        match request.method.as_str() {
            "ping" => Ok(serde_json::json!({})),
            // Resources and prompts are advertised in v1.0 capabilities; the lists
            // are empty until v1.1 implements subscriptions and recipe-prompt surfacing.
            "resources/list" => Ok(serde_json::json!({ "resources": [] })),
            "prompts/list" => Ok(serde_json::json!({ "prompts": [] })),
            _ => Err(JSONRPCError::new(
                JSONRPCErrorCode::METHOD_NOT_FOUND,
                format!("Method not found: {}", request.method),
            )),
        }
    }
}
