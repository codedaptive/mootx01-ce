use std::collections::HashMap;

use loopback_http::HTTPResponse;

use crate::frames::JSONRPCResponse;

pub fn json_rpc_http_response(response: Option<&JSONRPCResponse>) -> HTTPResponse {
    match response {
        None => HTTPResponse::new(202, HashMap::new(), Vec::new()),
        Some(response) => HTTPResponse::json(200, response.encoded()),
    }
}
