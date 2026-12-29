// codechi:test rit
use std::collections::HashMap;

use loopback_http::HTTPResponse;
use serving_lib::capacity_response;

#[test]
fn capacity_response_is_503_retry_after_5() {
    assert_eq!(
        capacity_response(),
        HTTPResponse {
            status: 503,
            headers: HashMap::from([
                ("Content-Type".to_string(), "application/json".to_string()),
                ("Retry-After".to_string(), "5".to_string()),
            ]),
            body: br#"{"error":"sse_capacity_exceeded"}"#.to_vec(),
        }
    );
}
