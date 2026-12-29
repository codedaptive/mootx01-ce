// codechi:test zit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use serving_lib::{forward_frame, FrameReply};

use super::bridge_fakes::{reply, FnPort, RecordingSink, NOTIFICATION};
use super::support::{NULL_ID, REQUEST, VALID_BODY};

const ERROR_500_EMPTY: &[u8] =
    br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: empty response (HTTP 500)"}}"#;
const NULL_500_EMPTY: &[u8] =
    br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"proxy: empty response (HTTP 500)"}}"#;
const DAEMON_ERROR_42: &[u8] = br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32700,"message":"Parse error"}}"#;

#[test]
fn forward_frame_status_disposition() {
    let rows: Vec<(&str, &[u8], Result<FrameReply, String>, Vec<&[u8]>)> = vec![
        ("status_200_valid_body_is_relayed_verbatim", REQUEST, reply(Some(200), VALID_BODY), vec![VALID_BODY]),
        (
            "status_201_non_empty_body_is_relayed_verbatim",
            REQUEST,
            reply(Some(201), b" \t{\"jsonrpc\":\"2.0\",\"id\":42,\"result\":{}}  "),
            vec![b" \t{\"jsonrpc\":\"2.0\",\"id\":42,\"result\":{}}  "],
        ),
        (
            "relayed body ending in a newline gets no second newline",
            REQUEST,
            reply(Some(200), b"{\"id\":42}\n"),
            vec![b"{\"id\":42}"],
        ),
        ("request 202 empty", REQUEST, reply(Some(202), b""), vec![br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: empty response (HTTP 202)"}}"#]),
        ("status_202_empty_notification_produces_no_frame", NOTIFICATION, reply(Some(202), b""), vec![]),
        ("request 202 body", REQUEST, reply(Some(202), VALID_BODY), vec![VALID_BODY]),
        ("notification 202 body", NOTIFICATION, reply(Some(202), VALID_BODY), vec![]),
        ("true id 500", br#"{"id":true}"#, reply(Some(500), b"boom"), vec![br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"proxy: HTTP 500"}}"#]),
        ("not json 500 empty", b"not json", reply(Some(500), b""), vec![NULL_500_EMPTY]),
        ("top-level number transport error", b"5", Err("daemon gone".to_string()), vec![br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"proxy: daemon gone"}}"#]),
        ("BOM 500 empty", b"\xef\xbb\xbf{\"id\":1}", reply(Some(500), b""), vec![br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"proxy: empty response (HTTP 500)"}}"#]),
        ("status_500_empty_body_produces_error_frame_echoing_id", REQUEST, reply(Some(500), b""), vec![ERROR_500_EMPTY]),
        (
            "status_0_empty_body_produces_error_frame_echoing_id",
            REQUEST,
            reply(Some(0), b""),
            vec![br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: empty response (HTTP 0)"}}"#],
        ),
        (
            "status_0_garbage_body_produces_error_frame_body_not_relayed",
            REQUEST,
            reply(Some(0), b"<html>garbage</html>"),
            vec![br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: HTTP 0"}}"#],
        ),
        (
            "status_503_non_json_body_produces_error_frame_body_not_relayed",
            REQUEST,
            reply(Some(503), b"<html><body>Service Unavailable</body></html>"),
            vec![br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: HTTP 503"}}"#],
        ),
        (
            "non-HTTP reply produces error frame",
            REQUEST,
            reply(None, VALID_BODY),
            vec![br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: non-HTTP response"}}"#],
        ),
        (
            "transport error produces escaped error frame",
            REQUEST,
            Err(r#"refused "127.0.0.1" \ now"#.to_string()),
            vec![br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: refused '127.0.0.1' \\ now"}}"#],
        ),
        (
            "transport error LF TAB",
            REQUEST,
            Err("daemon\ngone\tnow".to_string()),
            vec![br#"{"jsonrpc":"2.0","id":42,"error":{"code":-32603,"message":"proxy: daemon\ngone\tnow"}}"#],
        ),
        ("notification_any_failure_produces_no_frame", NOTIFICATION, reply(Some(500), b""), vec![]),
        ("notification transport error produces no frame", NOTIFICATION, Err("refused".to_string()), vec![]),
        ("null id 500 empty", NULL_ID, reply(Some(500), b""), vec![NULL_500_EMPTY]),
        ("status 500 JSON-RPC error body is relayed", REQUEST, reply(Some(500), DAEMON_ERROR_42), vec![DAEMON_ERROR_42]),
        ("notification 500 JSON-RPC error body produces no frame", NOTIFICATION, reply(Some(500), DAEMON_ERROR_42), vec![]),
    ];
    let mut failures = Vec::new();
    for (name, frame, answer, expected) in rows {
        let sink = RecordingSink::default();
        let posted = Mutex::new(Vec::new());
        forward_frame(&FnPort(|sent: &[u8]| {
            posted.lock().unwrap().push(sent.to_vec());
            answer.clone()
        }), frame, &sink);
        let actual = sink.frames();
        if actual != expected {
            failures.push(format!("{name}: assertion failed: left {actual:?}, right {expected:?}"));
        }
        if *posted.lock().unwrap() != vec![frame.to_vec()] {
            failures.push(format!("{name}: frame was not posted"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn daemon_restart_second_request_still_answered() {
    let calls = AtomicUsize::new(0);
    let port = FnPort(move |_: &[u8]| match calls.fetch_add(1, Ordering::SeqCst) {
        0 => reply(Some(200), br#"{"jsonrpc":"2.0","id":1,"result":{}}"#),
        _ => Err("Connection refused (os error 61)".to_string()),
    });
    let sink = RecordingSink::default();
    forward_frame(&port, br#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#, &sink);
    forward_frame(&port, br#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#, &sink);
    let expected: Vec<&[u8]> = vec![
        br#"{"jsonrpc":"2.0","id":1,"result":{}}"#,
        br#"{"jsonrpc":"2.0","id":2,"error":{"code":-32603,"message":"proxy: Connection refused (os error 61)"}}"#,
    ];
    assert_eq!(sink.frames(), expected);
}
