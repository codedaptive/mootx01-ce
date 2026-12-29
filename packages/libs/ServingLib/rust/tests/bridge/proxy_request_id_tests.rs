// codechi:test zit
use serving_lib::proxy_request_id;

#[test]
fn proxy_request_id_conformance_rows() {
    let nested = format!("{{\"id\":1,\"params\":{}0{}}}", "[".repeat(127), "]".repeat(127));
    let rows: &[(&str, &[u8], Option<&str>)] = &[
        ("numericID", br#"{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{}}"#, Some("42")),
        ("negative numeric id", br#"{"jsonrpc":"2.0","id":-7,"method":"x"}"#, Some("-7")),
        ("stringID", br#"{"jsonrpc":"2.0","id":"req-abc","method":"tools/call","params":{}}"#, Some(r#""req-abc""#)),
        ("stringIDWithQuotes", br#"{"jsonrpc":"2.0","id":"req\"x","method":"tools/call","params":{}}"#, Some(r#""req\"x""#)),
        ("string id with backslash", br#"{"jsonrpc":"2.0","id":"a\\b","method":"x"}"#, Some(r#""a\\b""#)),
        ("string id LF and unicode", b"{\"jsonrpc\":\"2.0\",\"id\":\"a\\nb\\u00e9\",\"method\":\"x\"}", Some("\"a\\nb\u{e9}\"")),
        ("LF", br#"{"id":"a\nb"}"#, Some(r#""a\nb""#)),
        ("CR", br#"{"id":"a\rb"}"#, Some(r#""a\rb""#)),
        ("TAB", br#"{"id":"a\tb"}"#, Some(r#""a\tb""#)),
        ("U+0001", br#"{"id":"a\u0001b"}"#, Some(r#""a\u0001b""#)),
        ("U+001F", br#"{"id":"a\u001fb"}"#, Some(r#""a\u001fb""#)),
        ("1.0", br#"{"id":1.0}"#, Some("1")),
        ("1.5", br#"{"id":1.5}"#, Some("1.5")),
        ("1e20", br#"{"id":1e20}"#, Some("1e+20")),
        ("1e400", br#"{"id":1e400}"#, Some("null")),
        ("escaped id key", b"{\"\x5cu0069d\":1.0}", Some("1")),
        ("int64 max plus one", br#"{"id":9223372036854775808}"#, Some("9223372036854775808")),
        ("large integer", br#"{"id":99999999999999999999}"#, Some("99999999999999999999")),
        ("int64 min minus one", br#"{"id":-9223372036854775809}"#, Some("-9223372036854775809")),
        ("BOM", b"\xef\xbb\xbf{\"id\":1}", Some("null")),
        ("invalid UTF-8", b"{\"id\":1,\"params\":\"\xff\"}", Some("null")),
        ("nesting 128", nested.as_bytes(), Some("null")),
        ("notificationReturnsNil", br#"{"jsonrpc":"2.0","method":"notifications/cancelled"}"#, None),
        ("null", br#"{"jsonrpc":"2.0","id":null,"method":"tools/call","params":{}}"#, Some("null")),
        ("true", br#"{"jsonrpc":"2.0","id":true,"method":"tools/call","params":{}}"#, Some("null")),
        ("false", br#"{"jsonrpc":"2.0","id":false,"method":"tools/call","params":{}}"#, Some("null")),
        ("object", br#"{"id":{}}"#, Some("null")),
        ("array id", br#"{"id":[1]}"#, Some("null")),
        ("top-level number", b"5", Some("null")),
        ("top-level string", br#""x""#, Some("null")),
        ("top-level true", b"true", Some("null")),
        ("top-level array", br#"[{"jsonrpc":"2.0","id":1,"method":"x"}]"#, Some("null")),
        ("malformed", b"not json at all {{", Some("null")),
        ("empty", b"", Some("null")),
    ];
    let mut failures = Vec::new();
    for (name, frame, expected) in rows {
        let actual = proxy_request_id(frame);
        if actual.as_deref() != *expected {
            failures.push(format!("{name}: assertion failed: left {actual:?}, right {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
