// codechi:test rit
use super::super::ManagerLaneListener;
use super::super::super::lane_http_request::LaneHttpRequest;
use super::super::super::lane_http_response::LaneHttpResponse;
use super::super::super::manager_lane_backend::ManagerLaneBackend;
use super::super::super::manager_lane_router::ManagerLaneRouter;
use super::super::super::manager_lane_test_support::test_gate;
use serde_json::Value;
use serving_lib::JSONRPCResponse;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

struct NoBackend;
impl ManagerLaneBackend for NoBackend {
    fn is_community_tool(&self, _: &str) -> bool { false }
    fn handle(&self, _: Value) -> Option<JSONRPCResponse> { None }
    fn lattice_response(&self) -> (u16, Vec<u8>) { (200, Vec::new()) }
    fn admin_estates_response(&self) -> (u16, Vec<u8>) { (200, Vec::new()) }
}

fn routed() -> ManagerLaneListener {
    let router = Arc::new(ManagerLaneRouter::new(test_gate().0, Arc::new(NoBackend)));
    ManagerLaneListener::new(router, Path::new("unused"))
}

fn with_route() -> ManagerLaneListener {
    let route = Arc::new(|_: &LaneHttpRequest| LaneHttpResponse::error(404, "not_found"));
    ManagerLaneListener::with_route(route, PathBuf::from("unused.port"), "unused")
}

#[test]
fn response_write_deadline_is_fifteen_seconds_unless_set() {
    let rows: [(&str, ManagerLaneListener, Duration); 3] = [
        ("new", routed(), Duration::from_secs(15)),
        ("with_route", with_route(), Duration::from_secs(15)),
        ("with_response_write_deadline", routed().with_response_write_deadline(Duration::from_secs(2)), Duration::from_secs(2)),
    ];
    for (row, listener, expected) in rows {
        assert_eq!(listener.response_write_deadline, expected, "{row}");
    }
}
