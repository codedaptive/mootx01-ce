// codechi:test rit
use super::ManagerLaneRouter;
use super::super::lane_http_request::LaneHttpRequest;
use super::super::lane_http_response::LaneHttpResponse;
use super::super::manager_lane_backend::ManagerLaneBackend;
use super::super::manager_lane_file_error::ManagerLaneFileError;
use super::super::manager_lane_test_support::{self as support, TestClock, PASSWORD, NONCE};
use super::super::manager_lane_verifier::ManagerLaneVerifier;
use super::super::manager_lane_verifier_store::ManagerLaneVerifierStore;
use super::super::server_signature::server_signature;
use crate::community::encode_base64::encode_base64;
use serde_json::{json, Value};
use serving_lib::{JSONRPCResponse, JsonValue};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct FakeBackend { calls: Mutex<Vec<Value>>, reply: Option<JSONRPCResponse> }
impl ManagerLaneBackend for FakeBackend {
    fn is_community_tool(&self, name: &str) -> bool {
        matches!(name, "moot_community_status" | "moot_community_capture" | "moot_community_obsidian_sync")
    }
    fn handle(&self, request: Value) -> Option<JSONRPCResponse> {
        self.calls.lock().unwrap().push(request.clone());
        let id = JsonValue::try_from(request.get("id")?.clone()).unwrap();
        Some(self.reply.clone().unwrap_or_else(|| JSONRPCResponse::ok(id, JsonValue::String("handled".into()))))
    }
    fn lattice_response(&self) -> (u16, Vec<u8>) { (200, b"{\"lattice\":true}".to_vec()) }
    fn admin_estates_response(&self) -> (u16, Vec<u8>) { (200, b"{\"estates\":[]}".to_vec()) }
}
struct FailingStore;
impl ManagerLaneVerifierStore for FailingStore {
    fn load(&self) -> Result<Option<ManagerLaneVerifier>, ManagerLaneFileError> { Err(ManagerLaneFileError { call: "load", code: 0 }) }
    fn save(&self, _: ManagerLaneVerifier) -> Result<(), ManagerLaneFileError> { Err(ManagerLaneFileError { call: "save", code: 0 }) }
}
fn request(method: &str, path: &str, body: &str) -> LaneHttpRequest {
    LaneHttpRequest { method: method.into(), path: path.into(), headers: BTreeMap::new(), body: body.as_bytes().to_vec(), truncated: false }
}
fn header(mut request: LaneHttpRequest, name: &str, value: &str) -> LaneHttpRequest {
    request.headers.insert(name.into(), value.into());
    request
}
fn error(response: LaneHttpResponse, status: u16, code: &str) {
    assert_eq!(response.status, status);
    assert_eq!(response.headers.get("Content-Type").map(String::as_str), Some("application/json"));
    assert_eq!(response.body, format!("{{\"error\":\"{code}\"}}").as_bytes());
}
fn setup_body(code: &str) -> String {
    let verifier = support::verifier(PASSWORD);
    json!({"code":code, "salt":encode_base64(&verifier.salt), "iterations":1, "storedKey":encode_base64(&verifier.stored_key), "serverKey":encode_base64(&verifier.server_key)}).to_string()
}
fn wire_login(router: &ManagerLaneRouter, code: &str) -> String {
    let setup = request("POST", "/manager/setup", &setup_body(code));
    let first = request("POST", "/manager/auth/start", &json!({"clientFirst":format!("n,,n=,r={NONCE}")}).to_string());
    let response = router.route(&setup);
    assert_eq!(response.status, 204);
    assert!(response.body.is_empty());
    let response = router.route(&first);
    assert_eq!(response.status, 200);
    let first_fields: Value = serde_json::from_slice(&response.body).unwrap();
    let server_first = first_fields["serverFirst"].as_str().unwrap();
    let final_message = support::client_final(server_first, PASSWORD);
    let without_proof = final_message.split(",p=").next().unwrap();
    let auth = format!("n=,r={NONCE},{server_first},{without_proof}");
    let signature = server_signature(&support::verifier(PASSWORD).server_key, auth.as_bytes()).unwrap();
    let finish = request("POST", "/manager/auth/finish", &json!({"exchange":first_fields["exchange"], "clientFinal":final_message}).to_string());
    for sent in [&setup, &first, &finish] {
        assert!(!String::from_utf8_lossy(&sent.body).contains(PASSWORD));
        for (name, value) in &sent.headers { assert!(!name.contains(PASSWORD)); assert!(!value.contains(PASSWORD)); }
    }
    let response = router.route(&finish);
    assert_eq!(response.status, 200);
    let fields: Value = serde_json::from_slice(&response.body).unwrap();
    assert_eq!(fields["expiresIn"], 1800);
    assert_eq!(fields["serverFinal"], format!("v={}", encode_base64(&signature)));
    fields["token"].as_str().unwrap().to_owned()
}
fn authorized(method: &str, path: &str, body: &str, token: &str) -> LaneHttpRequest {
    header(request(method, path, body), "authorization", &format!("Bearer {token}"))
}

#[test]
fn origin_rejected_before_authentication() {
    let (gate, _) = support::test_gate();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default()));
    let mut req = header(request("POST", "/manager/setup", "{}"), "origin", "https://example.test");
    req.headers.insert("host".into(), "evil.example".into());
    req.truncated = true;
    error(router.route(&req), 403, "forbidden_origin");
}
#[test]
fn non_loopback_host_is_421() {
    let (gate, _) = support::test_gate();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default()));
    for host in ["evil.example", "evil.example:4242", "127.0.0.1.evil.example", "localhost:65536", "localhost:000080", "[::2]"] {
        let mut req = header(request("GET", "/api/lattice", ""), "host", host); req.truncated = true;
        error(router.route(&req), 421, "misdirected_request");
    }
    for host in ["127.0.0.1", "127.0.0.1:53127", "LOCALHOST:80", "localhost:00080", "[::1]:8080", " localhost "] {
        error(router.route(&header(request("GET", "/api/lattice", ""), "host", host)), 401, "token_required");
    }
}
#[test]
fn truncated_body_is_413() {
    let (gate, _) = support::test_gate();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default()));
    let mut req = request("POST", "/manager/setup", "{}"); req.truncated = true;
    error(router.route(&req), 413, "payload_too_large");
}
#[test]
fn missing_and_unknown_bearer() {
    let (gate, _) = support::test_gate();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default()));
    for (method, path) in [("GET", "/api/lattice"), ("GET", "/other"), ("POST", "/other"), ("DELETE", "/other")] {
        error(router.route(&request(method, path, "")), 401, "token_required");
    }
    error(router.route(&header(request("GET", "/api/lattice", ""), "authorization", "Bearer unknown")), 401, "token_invalid");
    error(router.route(&header(request("GET", "/api/lattice", ""), "authorization", "Basic unknown")), 401, "token_required");
}
#[test]
fn verifier_store_failure_makes_auth_start_unavailable() {
    let gate = support::gate_with_store(Arc::new(FailingStore), TestClock::new());
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default()));
    error(router.route(&request("POST", "/manager/auth/start", &json!({"clientFirst":format!("n,,n=,r={NONCE}")}).to_string())), 503, "unavailable");
}
#[test]
fn password_never_on_wire_and_exchange_authenticates() {
    let (gate, _) = support::test_gate();
    let code = gate.open_setup_window().unwrap();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default()));
    let token = wire_login(&router, &code);
    assert_eq!(router.route(&authorized("GET", "/api/lattice", "", &token)).status, 200);
}
#[test]
fn scope_and_get_routing_with_token() {
    let (gate, _) = support::test_gate(); let code = gate.open_setup_window().unwrap();
    let backend = Arc::new(FakeBackend::default());
    let router = ManagerLaneRouter::new(gate, backend.clone()); let token = wire_login(&router, &code);
    for body in [r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_community_capture"}}"#, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_file_memory"}}"#, r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#] {
        error(router.route(&authorized("POST", "/mcp", body, &token)), 403, "not_in_scope");
        assert!(backend.calls.lock().unwrap().is_empty());
    }
    for body in [r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_memory_search"}}"#, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_community_status"}}"#] {
        let response = router.route(&authorized("POST", "/mcp", body, &token));
        assert_eq!(response.status, 200);
        assert_eq!(response.body, br#"{"jsonrpc":"2.0","id":1,"result":"handled"}"#);
    }
    assert_eq!(*backend.calls.lock().unwrap(), vec![
        json!({"jsonrpc":"2.0","id":1,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_memory_search"}}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_community_status"}}),
    ]);
    assert_eq!(router.route(&authorized("GET", "/api/lattice", "", &token)).body, b"{\"lattice\":true}");
    assert_eq!(router.route(&authorized("GET", "/api/admin/estates", "", &token)).body, b"{\"estates\":[]}");
    error(router.route(&authorized("GET", "/other", "", &token)), 404, "not_found");
    error(router.route(&authorized("POST", "/other", "", &token)), 404, "not_found");
    error(router.route(&authorized("DELETE", "/api/lattice", "", &token)), 405, "method_not_allowed");
}
#[test]
fn setup_shape_and_verifier_errors() {
    let (gate, _) = support::test_gate(); let code = gate.open_setup_window().unwrap();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default())); let valid = setup_body(&code);
    let mut extra: Value = serde_json::from_str(&valid).unwrap(); extra["extra"] = json!("x");
    for body in ["not json".to_owned(), "{}".to_owned(), r#"{"code":"x","salt":"!","iterations":1,"storedKey":"AA==","serverKey":"AA=="}"#.to_owned(), extra.to_string()] {
        error(router.route(&request("POST", "/manager/setup", &body)), 400, "bad_request");
    }
    let mut bad: Value = serde_json::from_str(&valid).unwrap(); bad["salt"] = json!("AA==");
    error(router.route(&request("POST", "/manager/setup", &bad.to_string())), 400, "bad_verifier");
    assert_eq!(router.route(&request("POST", "/manager/setup", &valid)).status, 204);
}
#[test]
fn setup_throttled_with_retry_after() {
    let (gate, _) = support::test_gate(); gate.open_setup_window().unwrap();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default()));
    let wrong = request("POST", "/manager/setup", &setup_body("wrong"));
    for _ in 0..5 { error(router.route(&wrong), 403, "setup_refused"); }
    let response = router.route(&wrong);
    assert_eq!(response.headers.get("Retry-After").map(String::as_str), Some("30"));
    error(response, 429, "throttled");
}
#[test]
fn exchange_wire_rejects_malformed_messages() {
    let (gate, _) = support::test_gate(); support::set_password(&gate, PASSWORD);
    let router = ManagerLaneRouter::new(gate.clone(), Arc::new(FakeBackend::default()));
    for body in ["{}", r#"{"clientFirst":"y,,n=,r=AQEBAQEBAQEBAQEBAQEBAQEB"}"#, r#"{"clientFirst":"n,,n=user,r=AQEBAQEBAQEBAQEBAQEBAQEB"}"#, r#"{"clientFirst":"n,,n=,r=YQ=="}"#, r#"{"clientFirst":"n,,n=,r=AQEBAQEBAQEBAQEBAQEBAQEB","extra":1}"#] {
        error(router.route(&request("POST", "/manager/auth/start", body)), 400, "bad_request");
    }
    let first = gate.start_exchange(&support::first_message()).unwrap();
    let bad = json!({"exchange": first.exchange, "clientFinal":"c=biws,r=wrong,p=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="}).to_string();
    error(router.route(&request("POST", "/manager/auth/finish", &bad)), 400, "bad_request");
    error(router.route(&request("POST", "/manager/auth/finish", &bad)), 401, "exchange_invalid");
}
#[test]
fn obsidian_community_tool_is_forwarded() {
    let (gate, _) = support::test_gate(); let code = gate.open_setup_window().unwrap();
    let backend = Arc::new(FakeBackend::default());
    let router = ManagerLaneRouter::new(gate, backend.clone()); let token = wire_login(&router, &code);
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_community_obsidian_sync"}}"#;
    assert_eq!(router.route(&authorized("POST", "/mcp", body, &token)).status, 200);
    assert_eq!(backend.calls.lock().unwrap()[0]["params"]["name"], "moot_community_obsidian_sync");
}
#[test]
fn rpc_notification_returns_202_without_body() {
    let (gate, _) = support::test_gate(); let code = gate.open_setup_window().unwrap();
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend::default())); let token = wire_login(&router, &code);
    let response = router.route(&authorized("POST", "/mcp", r#"{"jsonrpc":"2.0","method":"ping"}"#, &token));
    assert_eq!(response.status, 202); assert!(response.body.is_empty());
}
#[test]
fn rpc_body_that_is_not_a_request_is_400() {
    let (gate, _) = support::test_gate(); let code = gate.open_setup_window().unwrap();
    let backend = Arc::new(FakeBackend::default());
    let router = ManagerLaneRouter::new(gate, backend.clone()); let token = wire_login(&router, &code);
    let nested = |brackets: usize| format!(r#"{{"jsonrpc":"2.0","id":1,"method":"ping","params":{}{}}}"#, "[".repeat(brackets), "]".repeat(brackets));
    let refused = ["not json".to_owned(), "[]".to_owned(), r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#.to_owned(), r#"{"id":1,"method":"ping"}"#.to_owned(), r#"{"jsonrpc":"2.0","id":1,"method":7}"#.to_owned(), r#"{"jsonrpc":"2.0","id":1}"#.to_owned(), nested(127)];
    for body in refused {
        error(router.route(&authorized("POST", "/mcp", &body, &token)), 400, "bad_request");
        assert!(backend.calls.lock().unwrap().is_empty(), "{body}");
    }
    assert_eq!(router.route(&authorized("POST", "/mcp", &nested(126), &token)).status, 200);
    assert_eq!(backend.calls.lock().unwrap().len(), 1);
}
#[test]
fn rpc_reply_double_is_written_as_17g() {
    let (gate, _) = support::test_gate(); let code = gate.open_setup_window().unwrap();
    let reply = JSONRPCResponse::ok(JsonValue::Integer(1), JsonValue::Double(0.1));
    let router = ManagerLaneRouter::new(gate, Arc::new(FakeBackend { reply: Some(reply), ..Default::default() }));
    let token = wire_login(&router, &code);
    let response = router.route(&authorized("POST", "/mcp", r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#, &token));
    assert_eq!(response.status, 200);
    assert_eq!(response.headers.get("Content-Type").map(String::as_str), Some("application/json"));
    assert_eq!(response.body, br#"{"jsonrpc":"2.0","id":1,"result":0.10000000000000001}"#);
}
