//! `DispatchManagerLaneBackend`: the manager lane's backend over a
//! `ManagerLaneDispatch`. Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon/ManagerLane/ManagerLaneAriaBackend.swift.
//!
//! Same answers as the Swift twin (S-595):
//! - A hosted-estates call with no `id` is a notification and gets no reply,
//!   as every notification on the lane (S-563, S-595). `"id": null` is not
//!   one: with `params` it gets invalid params, without them the dispatcher's
//!   roster answer.
//! - The dispatcher, not this backend, answers the roster. It always holds its
//!   default host, so an empty roster (Swift's -32603) cannot arise here.

use serde_json::Value;
use serving_lib::JSONRPCResponse;

use super::manager_lane_backend::ManagerLaneBackend;
use super::manager_lane_dispatch::ManagerLaneDispatch;
use super::manager_lane_scope::ManagerLaneScope;

/// Serves what `ManagerLaneRouter` admits through a `ManagerLaneDispatch`.
pub struct DispatchManagerLaneBackend<D: ManagerLaneDispatch> {
    dispatch: D,
}

impl<D: ManagerLaneDispatch> DispatchManagerLaneBackend<D> {
    /// The backend over `dispatch`.
    pub fn new(dispatch: D) -> Self {
        Self { dispatch }
    }
}

impl<D: ManagerLaneDispatch> ManagerLaneBackend for DispatchManagerLaneBackend<D> {
    fn is_community_tool(&self, name: &str) -> bool {
        self.dispatch.is_community_tool(name)
    }

    fn handle(&self, request: Value) -> Option<JSONRPCResponse> {
        let id = request.get("id")?;
        if request.get("method").and_then(Value::as_str) != Some(ManagerLaneScope::HOSTED_ESTATES_METHOD) {
            return self.dispatch.authenticated(&request);
        }
        if request.get("params").is_some() {
            return Some(self.dispatch.invalid_params(id, "Invalid hosted estates request"));
        }
        Some(self.dispatch.hosted_estates(id))
    }

    fn lattice_response(&self) -> (u16, Vec<u8>) {
        self.dispatch.lattice()
    }

    fn admin_estates_response(&self) -> (u16, Vec<u8>) {
        self.dispatch.admin_estates()
    }
}

#[cfg(test)]
#[path = "dispatch_manager_lane_backend_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "dispatch_manager_lane_backend_twin_tests.rs"]
mod twin_tests;
