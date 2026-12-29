//! `LaneHttpRequest`: one HTTP request as the manager lane's router sees it.
//!
//! No test file of its own: a plain data type; read_lane_request_tests.rs
//! checks how it is filled, manager_lane_router_tests.rs how it is routed.

use std::collections::BTreeMap;

/// One parsed request. It derives no `Debug`: its headers carry the bearer
/// token and its body the setup verifier, and nothing logs either.
pub struct LaneHttpRequest {
    pub method: String,
    /// The request target without its query string.
    pub path: String,
    /// Header names in lower case; a repeated name keeps its last value.
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
    /// The body is shorter than the declared Content-Length: the read capped
    /// it at 1 MiB, or the peer stopped sending first. The router answers 413.
    pub truncated: bool,
}
