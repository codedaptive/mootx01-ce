//! `busy_response`: the answer to a connection accepted past the admission
//! limit.

use super::lane_http_response::LaneHttpResponse;

/// 503 `{"error":"busy"}` with `Retry-After: 1`.
pub(super) fn busy_response() -> LaneHttpResponse {
    let mut response = LaneHttpResponse::error(503, "busy");
    response.headers.insert("Retry-After".into(), "1".into());
    response
}

#[cfg(test)] #[path = "busy_response_tests.rs"] mod tests;
