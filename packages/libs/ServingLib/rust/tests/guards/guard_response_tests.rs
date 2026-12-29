// codechi:test rit
use std::collections::HashMap;

use loopback_http::HTTPResponse;
use serving_lib::{host_guard_response, origin_guard_response};

use super::support::get_request;

fn json_refusal(status: u16, body: &str) -> Option<HTTPResponse> {
    Some(HTTPResponse {
        status,
        headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
        body: body.as_bytes().to_vec(),
    })
}

#[test]
fn host_guard_response_refuses_a_present_non_loopback_host_with_421() {
    let refused = json_refusal(421, r#"{"error":"misdirected_request"}"#);
    let cases: [(&str, &[(&str, &str)], Option<HTTPResponse>); 6] = [
        ("absent Host", &[], None),
        ("loopback Host", &[("host", "127.0.0.1")], None),
        ("loopback Host with port", &[("host", "localhost:8080")], None),
        ("non-loopback Host", &[("host", "attacker.example.com")], refused.clone()),
        ("bracketed lookalike", &[("host", "[::1]evil")], refused.clone()),
        ("non-digit port", &[("host", "localhost:abc")], refused),
    ];
    for (row, headers, expected) in cases {
        assert_eq!(host_guard_response(&get_request(headers)), expected, "row: {row}");
    }
}

#[test]
fn origin_guard_response_refuses_a_present_non_loopback_origin_with_403() {
    let refused = json_refusal(403, r#"{"error":"forbidden_origin"}"#);
    let cases: [(&str, &[(&str, &str)], Option<HTTPResponse>); 5] = [
        ("absent Origin", &[], None),
        ("loopback Origin", &[("origin", "http://127.0.0.1:4242")], None),
        ("non-loopback Host is not this guard's", &[("host", "attacker.example.com")], None),
        ("foreign Origin", &[("origin", "https://evil.example")], refused.clone()),
        ("lookalike Origin", &[("origin", "http://localhost.evil")], refused),
    ];
    for (row, headers, expected) in cases {
        assert_eq!(origin_guard_response(&get_request(headers)), expected, "row: {row}");
    }
}
