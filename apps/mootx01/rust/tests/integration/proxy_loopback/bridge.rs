use serde_json::Value;

use crate::support::{http_resp, http_resp_garbage_status, spawn_proxy, stub_server, REQUEST, VALID_BODY};

#[test]
fn status_0_reply_produces_one_error_frame_echoing_id_and_relays_no_body() {
    let rows: [(&[u8], &str); 2] = [
        (b"", "proxy: empty response (HTTP 0)"),
        (b"<html>garbage</html>", "proxy: HTTP 0"),
    ];
    for (body, expected_message) in rows {
        let (port, _) = stub_server(vec![http_resp(200, "OK", b""), http_resp_garbage_status(body)]);
        let mut proxy = spawn_proxy(port);
        proxy.send(REQUEST);
        let (frames, _) = proxy.finish();
        assert_eq!(frames.len(), 1, "a status-0 reply must produce exactly one error frame: {frames:?}");
        assert!(!frames[0].contains("html"), "the body must not be relayed: {}", frames[0]);
        let f: Value = serde_json::from_str(&frames[0]).unwrap();
        assert_eq!(f["id"], 42);
        assert_eq!(f["error"]["code"], -32603);
        assert_eq!(f["error"]["message"], expected_message, "{body:?}");
    }
}

#[test]
fn daemon_reply_is_relayed_and_a_gone_daemon_gets_an_error_frame_and_one_log_line() {
    let (port, server) = stub_server(vec![http_resp(200, "OK", b""), http_resp(200, "OK", VALID_BODY)]);
    let mut proxy = spawn_proxy(port);
    proxy.send(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#);
    assert_eq!(proxy.next_frame(), r#"{"jsonrpc":"2.0","id":42,"result":{}}"#);
    server.join().unwrap();

    proxy.send(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#);
    let (frames, stderr) = proxy.finish();
    assert_eq!(frames.len(), 1, "frame 2 must produce exactly one response: {frames:?}");
    let f2: Value = serde_json::from_str(&frames[0]).unwrap();
    assert_eq!(f2["id"], 2, "frame 2 response must echo id 2");
    let message = f2["error"]["message"].as_str().expect("frame 2 must be a JSON-RPC error");
    let error = message.strip_prefix("proxy: ").expect("the error frame carries the transport error");
    assert!(!error.is_empty());
    assert_eq!(
        stderr,
        format!(
            "mootx01 proxy: bridging stdio ↔ http://127.0.0.1:{port}\n\
             mootx01 proxy: daemon request failed: {error}\n\
             mootx01 proxy: stdin closed, exiting\n"
        )
    );
}
