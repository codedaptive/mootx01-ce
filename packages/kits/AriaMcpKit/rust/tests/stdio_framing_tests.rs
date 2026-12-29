// codechi:test rit
//! Stdio framing unit tests.
//!
//! Cases: initialize round-trip, tools/list round-trip, parse error and
//! invalid request emit null-id responses, frame size cap, notifications,
//! ping and unknown method. The server runs against an in-memory Vec<u8>
//! reader/writer rather than real stdin/stdout so the tests can assert on the
//! bytes that would have been written. The nesting-depth cases live in
//! tests/integration/stdio/main.rs.
//!
//! Each test drives the message loop end-to-end:
//!   raw bytes → framing → parse → dispatch → response bytes.

#[path = "stdio_support.rs"]
mod stdio_support;

use stdio_support::{parse_first, run_with};

#[test]
fn initialize_round_trips_over_in_memory_io() {
    let frame = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": { "protocolVersion": "2024-11-05" }
    });
    let mut input = serde_json::to_vec(&frame).unwrap();
    input.push(b'\n');

    let output = run_with(&input);

    // Response must end with newline.
    assert_eq!(output.last(), Some(&b'\n'));

    let resp = parse_first(&output);
    let obj = resp.as_object().unwrap();
    assert_eq!(obj["jsonrpc"], "2.0");
    assert_eq!(obj["id"], 1);
    assert!(
        obj.contains_key("result"),
        "initialize must produce a result"
    );
}

#[test]
fn tools_list_round_trips_over_in_memory_io() {
    let frame = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "tools/list"
    });
    let mut input = serde_json::to_vec(&frame).unwrap();
    input.push(b'\n');

    let output = run_with(&input);

    assert_eq!(output.last(), Some(&b'\n'));
    let resp = parse_first(&output);
    let obj = resp.as_object().unwrap();
    let result = obj["result"].as_object().unwrap();
    let tools = result["tools"].as_array().unwrap();
    assert!(
        !tools.is_empty(),
        "tools/list must project the tool surface"
    );
}

#[test]
fn v2_tools_list_and_monitoring_status_round_trip_over_in_memory_io() {
    let list = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/list"
    });
    let monitoring = serde_json::json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": {"name": "moot_monitoring_status", "arguments": {}}
    });
    let mut input = serde_json::to_vec(&list).unwrap();
    input.push(b'\n');
    input.extend(serde_json::to_vec(&monitoring).unwrap());
    input.push(b'\n');

    let output = run_with(&input);
    let replies: Vec<serde_json::Value> = output
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).expect("response must be valid JSON"))
        .collect();
    assert_eq!(replies.len(), 2);
    let list_reply = replies.iter().find(|reply| reply["id"] == 1).expect("tools/list reply");
    let listed_names: std::collections::BTreeSet<String> = list_reply["result"]["tools"]
        .as_array().expect("tools/list array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name").to_owned())
        .collect();
    let selected_names: std::collections::BTreeSet<String> = aria_mcp::v2::catalog::selected_tools()
        .as_array().expect("selected catalog array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("selected tool name").to_owned())
        .collect();
    assert_eq!(listed_names, selected_names);
    assert!(listed_names.contains("moot_monitoring_status"));

    let call_reply = replies.iter().find(|reply| reply["id"] == 2).expect("monitoring reply");
    assert_eq!(call_reply["result"]["structuredContent"]["surface_version"], "v2");
    assert_eq!(call_reply["result"]["structuredContent"]["tool"], "moot_monitoring_status");
    assert_eq!(call_reply["result"]["structuredContent"]["meta"]["effect"], "read");
}

#[test]
fn parse_error_emits_null_id_response() {
    // Garbage line — not valid JSON.
    let input = b"{ not json\n";

    let output = run_with(input);

    let resp = parse_first(&output);
    let obj = resp.as_object().unwrap();
    assert!(obj.contains_key("id"), "JSON-RPC 2.0 requires id present on an error response");
    assert!(obj["id"].is_null(), "JSON-RPC 2.0 requires id null when the request carried no id");
    let error = obj["error"].as_object().unwrap();
    assert_eq!(error["code"], serde_json::json!(-32700_i64));
}

/// Verifies the frame size cap: a frame that exceeds `MAX_FRAME_BYTES`
/// without a newline terminator causes `run_stdio_loop` to close the input
/// cleanly rather than growing the buffer unboundedly. The writer gets no
/// response — no frame was ever dispatched — and the call returns without panic.
///
/// Sends `MAX_FRAME_BYTES + 1` bytes with NO newline. The in-memory Cursor
/// reader is used so the allocation is fast (zeroed pages). The test verifies:
///   1. The call returns (loop exited cleanly rather than spinning forever).
///   2. No response bytes were written (no frame was dispatched).
#[test]
fn oversized_frame_without_newline_produces_no_response() {
    use aria_mcp::server::MAX_FRAME_BYTES;

    // MAX_FRAME_BYTES + 1 bytes, NO newline — one byte over the cap.
    // BufReader will accumulate until it detects the cap is exceeded, then
    // read_line_capped returns None and the loop exits.
    let mut payload = vec![b'A'; MAX_FRAME_BYTES + 1];
    // Deliberately omit the 0x0A newline so the cap check is what terminates.
    assert!(!payload.contains(&b'\n'), "test payload must not contain a newline");

    let output = run_with(&payload);
    assert!(
        output.is_empty(),
        "oversized frame with no newline must produce no response; got {} bytes",
        output.len()
    );

    // Also verify: a VALID frame after the cap payload is NOT dispatched
    // (the loop exited before reaching it, so no late response arrives).
    let valid_frame = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let mut combined = serde_json::to_vec(&valid_frame).unwrap();
    combined.push(b'\n');
    payload.extend_from_slice(&combined);

    let output2 = run_with(&payload);
    assert!(
        output2.is_empty(),
        "after cap exceeded, subsequent frames must not be dispatched; got {} bytes",
        output2.len()
    );
}

#[test]
fn invalid_request_emits_null_id_response() {
    // Valid JSON but not a valid JSON-RPC envelope (wrong version).
    let frame = serde_json::json!({
        "jsonrpc": "1.0",
        "id": 2,
        "method": "ping"
    });
    let mut input = serde_json::to_vec(&frame).unwrap();
    input.push(b'\n');

    let output = run_with(&input);

    let resp = parse_first(&output);
    let obj = resp.as_object().unwrap();
    assert!(obj.contains_key("id"), "JSON-RPC 2.0 requires id present on an error response");
    assert!(obj["id"].is_null(), "JSON-RPC 2.0 requires id null when the request carried no id");
    let error = obj["error"].as_object().unwrap();
    assert_eq!(error["code"], serde_json::json!(-32600_i64));
}

#[test]
fn notification_produces_no_response() {
    // Notifications must not produce a reply per JSON-RPC 2.0.
    let frame = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });
    let mut input = serde_json::to_vec(&frame).unwrap();
    input.push(b'\n');

    let output = run_with(&input);
    // Writer must be empty — no reply to a notification.
    assert!(output.is_empty(), "notifications must produce no response");
}

#[test]
fn ping_returns_empty_object() {
    let frame = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 99,
        "method": "ping"
    });
    let mut input = serde_json::to_vec(&frame).unwrap();
    input.push(b'\n');

    let output = run_with(&input);

    let resp = parse_first(&output);
    let obj = resp.as_object().unwrap();
    assert_eq!(obj["id"], 99);
    assert_eq!(obj["result"], serde_json::json!({}));
}

#[test]
fn final_line_framing() {
    let rows: [(&str, &[u8], usize); 4] = [
        ("crlf_after_cr_only_line", b"\r\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\r\n", 1),
        ("crlf_after_cr_cr_line", b"\r\r\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\r\n", 1),
        ("unterminated_at_eof", b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}", 1),
        ("unterminated_cr_only_at_eof", b"\r", 0),
    ];
    for (name, input, replies) in rows {
        let output = run_with(input);
        if replies == 0 {
            assert!(output.is_empty(), "row {name}: no reply expected, got {output:?}");
            continue;
        }

        assert_eq!(output.last(), Some(&b'\n'), "row {name}: output must end in a newline");
        assert_eq!(
            output.iter().filter(|&&byte| byte == b'\n').count(),
            1,
            "row {name}: output must hold exactly one newline"
        );
        let response = parse_first(&output);
        let response = response.as_object().unwrap();
        assert_eq!(response["id"], 1, "row {name}: id");
        assert!(response.contains_key("result"), "row {name}: result present");
        assert!(!response.contains_key("error"), "row {name}: error absent");
    }
}

#[test]
fn unknown_method_returns_method_not_found() {
    let frame = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 5,
        "method": "totally/unknown"
    });
    let mut input = serde_json::to_vec(&frame).unwrap();
    input.push(b'\n');

    let output = run_with(&input);

    let resp = parse_first(&output);
    let obj = resp.as_object().unwrap();
    let error = obj["error"].as_object().unwrap();
    assert_eq!(error["code"], serde_json::json!(-32601_i64));
}
