//! `ManagerLaneRouter`: routes one manager lane HTTP request: the Origin,
//! Host and size checks, the setup and SCRAM exchange routes, the token
//! check, then the GET routes and the scoped JSON-RPC route. The open routes
//! are in route_open.rs, the JSON-RPC route in route_rpc.rs. Nothing here
//! logs a setup code, nonce, proof, key, token or request body.

use super::bearer_token::bearer_token;
use super::front_refusal::front_refusal;
use super::lane_http_request::LaneHttpRequest;
use super::lane_http_response::LaneHttpResponse;
use super::manager_lane_backend::ManagerLaneBackend;
use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_scope::ManagerLaneScope;
use super::refusal_response::refusal_response;
use std::sync::Arc;

/// Answers each lane request through the gate and the backend.
pub struct ManagerLaneRouter {
    pub(super) gate: Arc<ManagerLaneGate>,
    pub(super) backend: Arc<dyn ManagerLaneBackend>,
}

impl ManagerLaneRouter {
    pub const SETUP_PATH: &'static str = "/manager/setup";
    pub const AUTH_START_PATH: &'static str = "/manager/auth/start";
    pub const AUTH_FINISH_PATH: &'static str = "/manager/auth/finish";
    pub const RPC_PATH: &'static str = "/mcp";

    pub fn new(gate: Arc<ManagerLaneGate>, backend: Arc<dyn ManagerLaneBackend>) -> Self {
        Self { gate, backend }
    }

    /// Every error answer is JSON `{"error":"<code>"}`. `front_refusal`
    /// answers first: any `Origin` 403, a present Host that is not loopback
    /// 421, a truncated body 413. The setup and exchange routes take no
    /// token; every other request presents
    /// `Authorization: Bearer <token>` before its path is routed: GET of a
    /// scope path goes to the backend and any other GET is 404, `POST /mcp`
    /// is the JSON-RPC route and any other POST is 404, and any other method
    /// is 405.
    pub fn route(&self, request: &LaneHttpRequest) -> LaneHttpResponse {
        if let Some(refusal) = front_refusal(request) {
            return refusal;
        }
        if let Some(open) = self.open_route(request) {
            return open;
        }
        if let Err(refusal) = self.gate.authenticate(bearer_token(&request.headers)) {
            return refusal_response(refusal);
        }
        match request.method.as_str() {
            "GET" => self.get(&request.path),
            "POST" if request.path == Self::RPC_PATH => self.rpc(&request.body),
            "POST" => LaneHttpResponse::error(404, "not_found"),
            _ => LaneHttpResponse::error(405, "method_not_allowed"),
        }
    }

    /// A path in `ManagerLaneScope::GET_PATHS` goes to its backend answer,
    /// as JSON; any other is 404.
    fn get(&self, path: &str) -> LaneHttpResponse {
        let [lattice, admin_estates] = ManagerLaneScope::GET_PATHS;
        let (status, body) = if path == lattice {
            self.backend.lattice_response()
        } else if path == admin_estates {
            self.backend.admin_estates_response()
        } else {
            return LaneHttpResponse::error(404, "not_found");
        };
        LaneHttpResponse::json(status, body)
    }
}

#[cfg(test)] #[path = "manager_lane_router_tests.rs"] mod tests;
