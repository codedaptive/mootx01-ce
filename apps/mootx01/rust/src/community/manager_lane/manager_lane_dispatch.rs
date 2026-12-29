//! No test file of its own: a trait with no behaviour;
//! dispatch_manager_lane_backend_tests.rs drives the backend through a fake of
//! it.

use serde_json::Value;
use serving_lib::JSONRPCResponse;

pub trait ManagerLaneDispatch: Send + Sync {
    fn is_community_tool(&self, name: &str) -> bool;
    fn authenticated(&self, request: &Value) -> Option<JSONRPCResponse>;
    fn hosted_estates(&self, id: &Value) -> JSONRPCResponse;
    fn invalid_params(&self, id: &Value, message: &str) -> JSONRPCResponse;
    fn lattice(&self) -> (u16, Vec<u8>);
    fn admin_estates(&self) -> (u16, Vec<u8>);
}
