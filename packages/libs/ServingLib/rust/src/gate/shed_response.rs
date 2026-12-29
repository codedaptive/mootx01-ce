use std::collections::HashMap;

use loopback_http::HTTPResponse;

pub fn shed_response() -> HTTPResponse {
    HTTPResponse::new(
        503,
        HashMap::from([
            ("Content-Type".into(), "application/json".into()),
            ("Retry-After".into(), "1".into()),
        ]),
        br#"{"error":"service_unavailable","retry_after":1}"#.to_vec(),
    )
}
