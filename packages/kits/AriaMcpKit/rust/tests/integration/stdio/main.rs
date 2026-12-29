//! Stdio-loop integration tests: cases that drive `run_stdio_loop` with
//! frames at the parser's limits (nesting depth, repeated-key depth) and
//! non-UTF-8 bodies (UTF-16, a UTF-8 byte-order mark).

extern crate sqlcipher;

#[path = "../../stdio_support.rs"]
mod stdio_support;

use stdio_support::{parse_first, run_with};

fn null_id_error_for(frame: &[u8]) -> serde_json::Map<String, serde_json::Value> {
    let mut input = frame.to_vec();
    input.push(b'\n');
    let resp = parse_first(&run_with(&input));
    let obj = resp.as_object().unwrap();
    assert!(obj.contains_key("id"), "JSON-RPC 2.0 requires id present on an error response");
    assert!(obj["id"].is_null(), "JSON-RPC 2.0 requires id null when the request carried no id");
    obj["error"].as_object().unwrap().clone()
}

/// Nesting depth 127 is the deepest accepted: the frame parses, then fails as
/// a JSON-RPC envelope (an array is not a request).
#[test]
fn a_nesting_of_127_containers_is_not_a_parse_error() {
    let frame = [vec![b'['; 127], vec![b']'; 127]].concat();
    let error = null_id_error_for(&frame);
    assert_eq!(error["code"], serde_json::json!(-32600_i64));
}

#[test]
fn a_nesting_of_128_containers_is_a_parse_error() {
    let frame = [vec![b'['; 128], vec![b']'; 128]].concat();
    let error = null_id_error_for(&frame);
    assert_eq!(error["code"], serde_json::json!(-32700_i64));
    let message = error["message"].as_str().unwrap();
    assert!(
        message.starts_with("Parse error: "),
        "unexpected message: {message}"
    );
}

/// 500_000 open brackets stay under `MAX_FRAME_BYTES`, so the frame reaches the
/// parser, which must refuse it rather than recurse that deep.
#[test]
fn a_body_of_500k_open_brackets_is_a_parse_error() {
    let error = null_id_error_for(&vec![b'['; 500_000]);
    assert_eq!(error["code"], serde_json::json!(-32700_i64));
}

#[test]
fn a_repeated_key_with_a_too_deep_first_value_is_a_parse_error() {
    let frame = format!("{{\"a\":{}{},\"a\":1}}", "[".repeat(127), "]".repeat(127));
    let error = null_id_error_for(frame.as_bytes());
    assert_eq!(error["code"], -32700);
    assert!(error["message"].as_str().unwrap().starts_with("Parse error: "));
}

#[test]
fn a_utf16_body_is_a_parse_error() {
    let mut frame: Vec<u8> = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}"
        .iter().flat_map(|&byte| [byte, 0]).collect();
    frame.push(b'\n');
    let reply = run_with(&frame);
    let response = parse_first(&reply);
    assert!(response.get("id").unwrap().is_null(), "reply: {}", String::from_utf8_lossy(&reply));
    assert_eq!(response["error"]["code"], -32700, "reply: {}", String::from_utf8_lossy(&reply));
}

#[test]
fn a_utf8_bom_body_is_a_parse_error() {
    let mut frame = b"\xef\xbb\xbf{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}".to_vec();
    frame.push(b'\n');
    let reply = run_with(&frame);
    let response = parse_first(&reply);
    assert!(response.get("id").unwrap().is_null(), "reply: {}", String::from_utf8_lossy(&reply));
    assert_eq!(response["error"]["code"], -32700, "reply: {}", String::from_utf8_lossy(&reply));
}
