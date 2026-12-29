// codechi:test rit
use std::collections::HashMap;

use loopback_http::HTTPResponse;
use serving_lib::shed_response;

#[test]
fn shed_response_is_503_retry_after_1() {
    assert_eq!(
        shed_response(),
        HTTPResponse {
            status: 503,
            headers: HashMap::from([
                ("Content-Type".to_string(), "application/json".to_string()),
                ("Retry-After".to_string(), "1".to_string()),
            ]),
            body: br#"{"error":"service_unavailable","retry_after":1}"#.to_vec(),
        }
    );
}
