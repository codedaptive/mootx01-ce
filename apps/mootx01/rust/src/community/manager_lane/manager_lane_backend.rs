//! `ManagerLaneBackend`: what the manager lane router forwards admitted
//! requests to.
//!
//! No test file of its own: a trait with no behaviour;
//! manager_lane_router_tests.rs drives the router through a fake of it.

use serde_json::Value;
use serving_lib::JSONRPCResponse;

pub trait ManagerLaneBackend: Send + Sync {
    fn is_community_tool(&self, name: &str) -> bool;
    fn handle(&self, request: Value) -> Option<JSONRPCResponse>;
    fn lattice_response(&self) -> (u16, Vec<u8>);
    fn admin_estates_response(&self) -> (u16, Vec<u8>);
}
