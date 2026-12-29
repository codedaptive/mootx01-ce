// codechi:test rit
use std::collections::HashMap;

use loopback_http::{HTTPRequest, HTTPResponse};
use serving_lib::{route_serving_request, JsonValue, ServingHostRoutes};

use crate::first_party::support::profile::mootx01_profile;
use crate::frames::support::RecordingHandler;

struct FixedRoutes;

impl ServingHostRoutes for FixedRoutes {
    fn get(&self, request: &HTTPRequest) -> Option<HTTPResponse> {
        (request.path == "/api/known").then(|| HTTPResponse::new(200, HashMap::new(), b"known".to_vec()))
    }

    fn post(&self, request: &HTTPRequest) -> Option<HTTPResponse> {
        (request.path == "/api/control").then(|| HTTPResponse::new(204, HashMap::new(), Vec::new()))
    }
}

const TOOLS_LIST: &str = r#"{"jsonrpc":"2.0","id":9,"method":"tools/list"}"#;
const JSON: &[(&str, &str)] = &[("Content-Type", "application/json")];
const FORBIDDEN: &str = r#"{"error":"forbidden_origin"}"#;
const MISDIRECTED: &str = r#"{"error":"misdirected_request"}"#;
const NOT_FOUND: &str = r#"{"error":"not_found"}"#;

fn pairs(list: &[(&str, &str)]) -> HashMap<String, String> {
    list.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect()
}

fn route(method: &str, path: &str, headers: &[(&str, &str)], body: &str, handler: &RecordingHandler) -> HTTPResponse {
    let request =
        HTTPRequest::new(method.into(), path.into(), String::new(), pairs(headers), body.as_bytes().to_vec(), 0);
    route_serving_request(&request, &mootx01_profile(), handler, &FixedRoutes)
}

type Row = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)], &'static str, u16,
    &'static [(&'static str, &'static str)], &'static str, usize);

#[test]
fn route_serving_request_answers_fixed_bodies() {
    let rows: [Row; 18] = [
        ("cross origin", "POST", "/", &[("origin", "http://evil.example.com")], TOOLS_LIST, 403, JSON, FORBIDDEN, 0),
        ("loopback-prefix spoof origin", "POST", "/", &[("origin", "http://localhost.evil")], TOOLS_LIST, 403, JSON,
            FORBIDDEN, 0),
        ("origin before first-party", "POST", "/mcp/first-party", &[("origin", "http://evil.example.com")], TOOLS_LIST,
            403, JSON, FORBIDDEN, 0),
        ("first-party path", "POST", "/mcp/first-party", &[], TOOLS_LIST, 404, JSON, NOT_FOUND, 0),
        ("first-party subpath", "GET", "/mcp/first-party/session/challenge", &[], "", 404, JSON, NOT_FOUND, 0),
        ("GET non-loopback Host", "GET", "/api/known", &[("host", "attacker.example.com")], "", 421, JSON, MISDIRECTED, 0),
        ("GET bracket lookalike Host", "GET", "/api/known", &[("host", "[::1]evil")], "", 421, JSON, MISDIRECTED, 0),
        ("GET non-digit port Host", "GET", "/api/known", &[("host", "localhost:abc")], "", 421, JSON, MISDIRECTED, 0),
        ("GET loopback Host", "GET", "/api/known", &[("host", "127.0.0.1")], "", 200, &[], "known", 0),
        ("GET absent Host", "GET", "/api/known", &[], "", 200, &[], "known", 0),
        ("GET unknown path", "GET", "/api/events", &[], "", 404, JSON, NOT_FOUND, 0),
        ("PUT", "PUT", "/", &[], "", 405, &[("Content-Type", "application/json"), ("Allow", "POST")],
            r#"{"error":"method_not_allowed"}"#, 0),
        ("POST non-loopback Host", "POST", "/", &[("host", "attacker.example.com")], TOOLS_LIST, 421, JSON,
            MISDIRECTED, 0),
        ("POST evil.example Host on host route", "POST", "/api/control", &[("host", "evil.example")], TOOLS_LIST, 421,
            JSON, MISDIRECTED, 0),
        ("Host refused before Origin", "POST", "/", &[("host", "evil.example"), ("origin", "https://evil.example")],
            TOOLS_LIST, 421, JSON, MISDIRECTED, 0),
        ("PUT non-loopback Host", "PUT", "/", &[("host", "evil.example")], "", 421, JSON, MISDIRECTED, 0),
        ("host POST route", "POST", "/api/control", &[], TOOLS_LIST, 204, &[], "", 0),
        ("notification", "POST", "/", &[], r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, 202, &[], "", 1),
    ];
    for (name, method, path, headers, body, status, response_headers, response_body, handled) in rows {
        let handler = RecordingHandler::default();
        let response = route(method, path, headers, body, &handler);
        assert_eq!(response.status, status, "row: {name}");
        assert_eq!(response.headers, pairs(response_headers), "row: {name}");
        assert_eq!(String::from_utf8_lossy(&response.body), response_body, "row: {name}");
        assert_eq!(handler.received.lock().unwrap().len(), handled, "row: {name}");
    }
}

#[test]
fn route_serving_request_answers_json_rpc() {
    let rows: [(&str, &str, &[(&str, &str)], &str); 2] = [
        ("dispatched request", TOOLS_LIST, &[], r#"{"jsonrpc":"2.0","id":9,"result":{"method":"tools/list"}}"#),
        ("loopback origin", TOOLS_LIST, &[("origin", "http://127.0.0.1:4242")],
            r#"{"jsonrpc":"2.0","id":9,"result":{"method":"tools/list"}}"#),
    ];
    for (name, body, headers, expected) in rows {
        let response = route("POST", "/", headers, body, &RecordingHandler::default());
        assert_eq!(response.status, 200, "row: {name}");
        assert_eq!(response.headers, pairs(JSON), "row: {name}");
        assert_eq!(JsonValue::parse(&response.body), JsonValue::parse(expected.as_bytes()), "row: {name}");
    }
}
