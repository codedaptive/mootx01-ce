use std::collections::HashMap;

use loopback_http::HTTPResponse;

pub fn capacity_response() -> HTTPResponse {
    HTTPResponse::new(
        503,
        HashMap::from([
            ("Content-Type".into(), "application/json".into()),
            ("Retry-After".into(), "5".into()),
        ]),
        br#"{"error":"sse_capacity_exceeded"}"#.to_vec(),
    )
}
