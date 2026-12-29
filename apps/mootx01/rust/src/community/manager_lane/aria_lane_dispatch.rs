//! `AriaLaneDispatch`: the manager lane's `ManagerLaneDispatch` over
//! AriaMcpKit's `Dispatcher`; built with `amk-community-hook`.
//!
//! Its one manager session is opened with
//! `AuthenticatedLane::manager_session(&ManagerLaneCapability)`, the serve's
//! capability.
//!
//! No test file of its own: it needs a real AriaMcpKit dispatcher, so any
//! test of it is an integration test, not a unit test.

use std::sync::Arc;

use aria_mcp::community_handler::{AuthenticatedLane, CommunityToolHandler, ManagerLaneCapability};
use aria_mcp::dispatcher::Dispatcher;
use serde_json::Value;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JSONRPCRequest, JSONRPCResponse, JsonValue};

use super::invalid_params_response::invalid_params_response;
use super::lane_json_value::lane_json_value;
use super::manager_lane_dispatch::ManagerLaneDispatch;

/// The lane's calls into one AriaMcpKit dispatcher, on one manager session.
///
/// The session is minted once, in `new`, and held for the lane run: the
/// provider keys its cursors by session id and clears sessions only all at
/// once, so a session per request would strand cursors (as the Swift twin,
/// ManagerLaneAriaBackend.swift, explains).
pub struct AriaLaneDispatch {
    dispatcher: Arc<Dispatcher>,
    handler: Arc<dyn CommunityToolHandler>,
    lane: AuthenticatedLane,
}

impl AriaLaneDispatch {
    /// The lane over `dispatcher`, classifying tool names through `handler`;
    /// its session is opened with the serve's `capability`.
    pub fn new(
        dispatcher: Arc<Dispatcher>,
        handler: Arc<dyn CommunityToolHandler>,
        capability: ManagerLaneCapability,
    ) -> Self {
        Self { dispatcher, handler, lane: AuthenticatedLane::manager_session(&capability) }
    }
}

impl ManagerLaneDispatch for AriaLaneDispatch {
    fn is_community_tool(&self, name: &str) -> bool {
        self.handler.is_community_tool(name)
    }

    fn authenticated(&self, request: &Value) -> Option<JSONRPCResponse> {
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let converted = match lane_json_value(request.clone()) {
            Ok(converted) => converted,
            Err(error) => return Some(failure(&id, error)),
        };
        let Some(decoded) = JSONRPCRequest::decode(&converted) else {
            return Some(failure(&id, JSONRPCError::new(JSONRPCErrorCode::INVALID_REQUEST, "Invalid request")));
        };
        self.dispatcher.handle_authenticated(&decoded, &self.lane)
    }

    fn hosted_estates(&self, id: &Value) -> JSONRPCResponse {
        let wire_id = match lane_json_value(id.clone()) {
            Ok(wire_id) => wire_id,
            Err(error) => return JSONRPCResponse::failure(JsonValue::Null, error),
        };
        match lane_json_value(self.dispatcher.hosted_estates_listing()) {
            Ok(listing) => JSONRPCResponse::ok(wire_id, listing),
            Err(error) => JSONRPCResponse::failure(wire_id, error),
        }
    }

    fn invalid_params(&self, id: &Value, message: &str) -> JSONRPCResponse {
        invalid_params_response(id, message)
    }

    fn lattice(&self) -> (u16, Vec<u8>) {
        let snapshot = self.dispatcher.lattice_snapshot();
        (snapshot.status, snapshot.body)
    }

    fn admin_estates(&self) -> (u16, Vec<u8>) {
        let snapshot = self.dispatcher.admin_estates_snapshot();
        (snapshot.status, snapshot.body)
    }
}

fn failure(id: &Value, error: JSONRPCError) -> JSONRPCResponse {
    JSONRPCResponse::failure(lane_json_value(id.clone()).unwrap_or(JsonValue::Null), error)
}
