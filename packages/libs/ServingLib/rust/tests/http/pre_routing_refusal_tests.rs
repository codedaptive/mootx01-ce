// codechi:test rit
use std::collections::HashMap;

use loopback_http::HTTPRequest;
use serving_lib::pre_routing_refusal;

use crate::first_party::support::profile::mootx01_profile;

const MISDIRECTED: &str = r#"{"error":"misdirected_request"}"#;
const FORBIDDEN: &str = r#"{"error":"forbidden_origin"}"#;
const NOT_FOUND: &str = r#"{"error":"not_found"}"#;

type Row = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)], Option<(u16, &'static str)>);

#[test]
fn pre_routing_refusal_answers_in_order() {
    let rows: [Row; 8] = [
        ("loopback POST", "POST", "/", &[], None),
        ("loopback GET", "GET", "/api/known", &[("host", "127.0.0.1")], None),
        ("foreign Host", "POST", "/", &[("host", "attacker.example.com")], Some((421, MISDIRECTED))),
        ("foreign Origin", "POST", "/", &[("origin", "http://evil.example.com")], Some((403, FORBIDDEN))),
        ("first-party path", "POST", "/mcp/first-party", &[], Some((404, NOT_FOUND))),
        ("first-party subpath", "GET", "/mcp/first-party/session/challenge", &[], Some((404, NOT_FOUND))),
        ("Host before Origin", "POST", "/", &[("host", "evil.example"), ("origin", "https://evil.example")],
            Some((421, MISDIRECTED))),
        ("Origin before first-party", "POST", "/mcp/first-party", &[("origin", "http://evil.example.com")],
            Some((403, FORBIDDEN))),
    ];
    let json = HashMap::from([("Content-Type".to_string(), "application/json".to_string())]);
    for (name, method, path, headers, expected) in rows {
        let headers = headers.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        let request = HTTPRequest::new(method.into(), path.into(), String::new(), headers, Vec::new(), 0);
        let refusal = pre_routing_refusal(&request, &mootx01_profile());
        let actual = refusal.map(|response| {
            assert_eq!(response.headers, json, "row: {name}");
            (response.status, String::from_utf8_lossy(&response.body).into_owned())
        });
        assert_eq!(actual, expected.map(|(status, body)| (status, body.to_string())), "row: {name}");
    }
}
