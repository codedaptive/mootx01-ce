// codechi:test rit
use loopback_http::HTTPResponse;
use serving_lib::{capacity_response, shed_response};

use super::write_serving_response::write_serving_response;

#[test]
fn write_serving_response_writes_the_refusal_wire_bytes() {
    let cases: [(&str, HTTPResponse, &str); 4] = [
        (
            "gate shed",
            shed_response(),
            "HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nRetry-After: 1\r\nContent-Length: 47\r\nConnection: close\r\n\r\n{\"error\":\"service_unavailable\",\"retry_after\":1}",
        ),
        (
            "SSE capacity",
            capacity_response(),
            "HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nRetry-After: 5\r\nContent-Length: 33\r\nConnection: close\r\n\r\n{\"error\":\"sse_capacity_exceeded\"}",
        ),
        (
            "misdirected Host",
            HTTPResponse::json(421, br#"{"error":"misdirected_request"}"#.to_vec()),
            "HTTP/1.1 421 Misdirected Request\r\nContent-Type: application/json\r\nContent-Length: 31\r\nConnection: close\r\n\r\n{\"error\":\"misdirected_request\"}",
        ),
        (
            "forbidden Origin",
            HTTPResponse::json(403, br#"{"error":"forbidden_origin"}"#.to_vec()),
            "HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: 28\r\nConnection: close\r\n\r\n{\"error\":\"forbidden_origin\"}",
        ),
    ];
    for (row, response, expected) in cases {
        let mut written = Vec::new();
        write_serving_response(&mut written, &response);
        assert_eq!(String::from_utf8_lossy(&written), expected, "row: {row}");
    }
}
