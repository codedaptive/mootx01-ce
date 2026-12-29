use loopback_http::{HTTPRequest, HTTPResponse};

use super::is_origin_allowed;

pub fn origin_guard_response(req: &HTTPRequest) -> Option<HTTPResponse> {
    if is_origin_allowed(req.origin()) {
        return None;
    }
    Some(HTTPResponse::json(403, br#"{"error":"forbidden_origin"}"#.to_vec()))
}
