use loopback_http::{HTTPRequest, HTTPResponse};

use super::is_loopback_host;

pub fn host_guard_response(req: &HTTPRequest) -> Option<HTTPResponse> {
    if is_loopback_host(req.headers.get("host").map(String::as_str)) {
        return None;
    }
    Some(HTTPResponse::json(421, br#"{"error":"misdirected_request"}"#.to_vec()))
}
