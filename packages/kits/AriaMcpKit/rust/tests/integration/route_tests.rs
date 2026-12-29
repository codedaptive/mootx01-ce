// codechi:test rit
use std::collections::HashMap;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::http_server::test_seams::route;
use loopback_http::HTTPRequest;

fn request(method: &str, path: &str, body: &str, host: &str, origin: Option<&str>) -> HTTPRequest {
    let mut headers = HashMap::from([
        ("host".to_string(), host.to_string()),
        ("content-type".to_string(), "application/json".to_string()),
    ]);
    if let Some(origin) = origin {
        headers.insert("origin".to_string(), origin.to_string());
    }
    let body = body.as_bytes().to_vec();
    let length = i64::try_from(body.len()).expect("the body is a few bytes");
    HTTPRequest::new(method.to_string(), path.to_string(), String::new(), headers, body, length)
}

#[test]
fn route_answers_through_the_serving_lib_router() {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None);
    let parse_error_prefix = r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700"#;
    let host = "127.0.0.1:4242";
    let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let cases: [(&str, HTTPRequest, u16, &str, bool); 9] = [
        ("PUT", request("PUT", "/mcp", "", host, None), 405, r#"{"error":"method_not_allowed"}"#, false),
        ("GET unknown path", request("GET", "/nope", "", host, None), 404, r#"{"error":"not_found"}"#, false),
        (
            "notification",
            request("POST", "/mcp", r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, host, None),
            202,
            "",
            false,
        ),
        ("parse error", request("POST", "/mcp", "{", host, None), 200, parse_error_prefix, true),
        ("control lock", request("POST", "/api/control/lock", "", host, None), 200, r#"{"ok":true}"#, false),
        (
            "ping",
            request("POST", "/mcp", ping, host, None),
            200,
            r#"{"jsonrpc":"2.0","id":1,"result":{}}"#,
            false,
        ),
        (
            "control grants",
            request("GET", "/api/control/grants", "", host, None),
            200,
            r#"{"tier":null,"expiresAt":null}"#,
            false,
        ),
        (
            "foreign origin",
            request("POST", "/mcp", ping, host, Some("http://evil.example.com")),
            403,
            r#"{"error":"forbidden_origin"}"#,
            false,
        ),
        (
            "foreign host",
            request("POST", "/mcp", ping, "evil.example.com", Some("http://127.0.0.1:4242")),
            421,
            r#"{"error":"misdirected_request"}"#,
            false,
        ),
    ];
    for (row, request, status, body, prefix_only) in cases {
        let (actual_status, actual_body) = route(&request, &dispatcher, None);
        let actual_body = String::from_utf8_lossy(&actual_body).into_owned();
        assert_eq!(actual_status, status, "row: {row}");
        if prefix_only {
            assert!(actual_body.starts_with(body), "row: {row}, body: {actual_body}");
        } else {
            assert_eq!(actual_body, body, "row: {row}");
        }
    }
}
