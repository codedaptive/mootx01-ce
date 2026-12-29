// codechi:test zit
use super::super::*;
use super::support::*;
use serde_json::Value;

// ── Rpc ───────────────────────────────────────────────────────────────────

#[test]
fn rpc_notification_empty_stdout_exit_0() {
    // Frame with no "id" field → notification → Ok(None) from transport.
    let mut transport = make_transport("http", None, |_, expect_id| {
        assert!(expect_id.is_none(), "notification must send expect_id=None");
        Ok(None)
    });
    let frame = r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{}}"#;
    let outcome = rpc_engine(frame, &mut transport);
    assert_eq!(outcome.code, 0);
    assert!(outcome.stdout.is_none());
}

#[test]
fn rpc_error_member_exit_1_stdout_is_response_frame_not_ok_false_shape() {
    // Error-member response → exit 1, stdout = the response frame itself
    // via serialize_stdout (NOT the {"error":"…","ok":false} botLink shape).
    let error_resp = serde_json::json!({
        "jsonrpc": "2.0", "id": 5,
        "error": {"code": -32600, "message": "Invalid Request"}
    });
    let mut transport = make_transport("http", None, {
        let r = error_resp.clone();
        move |_, _| Ok(Some(r.clone()))
    });
    let frame = r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{}}"#;
    let outcome = rpc_engine(frame, &mut transport);
    assert_eq!(outcome.code, 1);
    let stdout_str = serialize_stdout(outcome.stdout.as_ref().unwrap());
    // Byte-compare: stdout IS the response frame, one line,
    // sorted keys (error < id < jsonrpc; code < message inside error).
    assert_eq!(
        stdout_str,
        r#"{"error":{"code":-32600,"message":"Invalid Request"},"id":5,"jsonrpc":"2.0"}"#
    );
    // And it is NOT the {"error":…,"ok":false} botLink shape.
    assert!(!stdout_str.contains(r#""ok":false"#), "G-3: must not be ok:false shape: {stdout_str}");
    // Must contain the protocol-level error.
    assert!(stdout_str.contains(r#""error""#));
    assert!(stdout_str.contains("Invalid Request"));
}

#[test]
fn rpc_is_error_result_exit_2() {
    let resp = serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "result": {"isError": true, "content": []}
    });
    let mut transport = make_transport("http", None, {
        let r = resp.clone();
        move |_, _| Ok(Some(r.clone()))
    });
    let frame = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{}}"#;
    let outcome = rpc_engine(frame, &mut transport);
    assert_eq!(outcome.code, TOOL_ERROR);
}

#[test]
fn rpc_string_id_value_equality() {
    // String-id frame → transport called with Some(String-value "myid") →
    // response with matching string id → outcome ok.
    let mut transport = make_transport("http", None, |frame, expect_id| {
        // Verify the transport received the string id.
        assert_eq!(expect_id, Some(&Value::String("myid".into())));
        let v: Value = serde_json::from_slice(frame).unwrap();
        let id = v["id"].clone();
        Ok(Some(serde_json::json!({
            "jsonrpc": "2.0", "id": id,
            "result": {"ok": true}
        })))
    });
    let frame = r#"{"jsonrpc":"2.0","id":"myid","method":"tools/call","params":{}}"#;
    let outcome = rpc_engine(frame, &mut transport);
    assert_eq!(outcome.code, 0);
}

#[test]
fn rpc_not_json_object_exits_64() {
    let mut transport = make_transport("http", None, |_, _| Ok(None));
    let outcome = rpc_engine("not-json", &mut transport);
    assert_eq!(outcome.code, 64);
    let stdout_str = serialize_stdout(outcome.stdout.as_ref().unwrap());
    assert_eq!(stdout_str, r#"{"error":"rpc frame is not a JSON object","ok":false}"#);
}

// ── rpc forwards caller's original bytes verbatim on the wire ───────

#[test]
fn p10_rpc_wire_bytes_verbatim() {
    // `rpc` passes caller bytes through untouched: caller key order is kept
    // and slashes are unescaped on the wire (`call`, by contrast, builds its
    // own frame). serde_json here has preserve_order and never escapes
    // slashes, so a decode-and-re-encode of this exact frame could
    // coincidentally byte-match; the test still pins the verbatim contract,
    // since frames with whitespace would diverge under any re-encode.
    let canned_result = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 7,
        "result": {"content": [{"type": "text", "text": "ok"}], "isError": false}
    });
    let (port, bodies) = stub_server_capturing(vec![
        http_ok(canned_result.to_string().as_bytes()),
    ]);
    let mut transport = http_transport(port, format!("http://127.0.0.1:{port}"));

    // Deliberately non-sorted keys and a slash-bearing method: the wire must
    // carry these bytes exactly. The sorted-stdout rule governs stdout only.
    let frame = r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"moot_foo"}}"#;
    let outcome = rpc_engine(frame, &mut transport);
    assert_eq!(outcome.code, 0);

    let captured = bodies.lock().unwrap();
    assert!(!captured.is_empty(), "stub must have received a request");
    // The body on the wire must be byte-identical to the input frame:
    // key order preserved (jsonrpc before id), slash in "tools/call"
    // unescaped (not "tools\/call").
    assert_eq!(
        captured[0],
        frame.as_bytes(),
        "rpc must forward caller bytes verbatim; decode-and-re-encode changes key order and escapes slashes"
    );
}
