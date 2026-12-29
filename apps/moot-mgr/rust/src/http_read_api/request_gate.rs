//! `request_gate`: the Host, Origin and body refusals every request passes before routing.

use super::http_request::HttpRequest;
use super::{is_loopback_host, is_origin_allowed};

/// The request gate: the refusals every request passes before routing, for every
/// method and route. The checks run in order, so a request that fails more than
/// one gets the first refusal it hits: Host (421), then Origin (403), then a
/// truncated body (413). Returns `None` when the request may proceed to routing.
pub(super) fn request_gate(request: &HttpRequest) -> Option<(u16, String, Vec<u8>)> {
    if !is_loopback_host(request.host.as_deref()) {
        return Some((
            421,
            "application/json".to_string(),
            br#"{"error":"misdirected_request"}"#.to_vec(),
        ));
    }
    if !is_origin_allowed(request.origin.as_deref()) {
        return Some((
            403,
            "application/json".to_string(),
            br#"{"error":"forbidden_origin"}"#.to_vec(),
        ));
    }
    if request.is_body_truncated() {
        return Some((
            413,
            "application/json".to_string(),
            br#"{"error":"payload_too_large"}"#.to_vec(),
        ));
    }
    None
}
