//! `front_refusal`: the checks every loopback lane port makes before it
//! routes a request (the manager lane and the setup-control port).

use serving_lib::is_loopback_host;

use super::lane_http_request::LaneHttpRequest;
use super::lane_http_response::LaneHttpResponse;

/// The refusal for `request`, or `None` when it passes, checked in this
/// order. A browser always sends `Origin` and moot-mgr and the CLI never
/// do, so any `Origin` is 403 `forbidden_origin`. Then a present Host that
/// is not loopback is 421 `misdirected_request` (`is_loopback_host`), and a
/// truncated body 413 `payload_too_large`.
pub(super) fn front_refusal(request: &LaneHttpRequest) -> Option<LaneHttpResponse> {
    if request.headers.contains_key("origin") {
        return Some(LaneHttpResponse::error(403, "forbidden_origin"));
    }
    if !is_loopback_host(request.headers.get("host").map(String::as_str)) {
        return Some(LaneHttpResponse::error(421, "misdirected_request"));
    }
    request.truncated.then(|| LaneHttpResponse::error(413, "payload_too_large"))
}

#[cfg(test)] #[path = "front_refusal_tests.rs"] mod tests;
