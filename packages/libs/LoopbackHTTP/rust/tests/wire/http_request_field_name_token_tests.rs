// codechi:test zit
use super::socket_pair::read_request;
use loopback_http::HTTPRequest;
use std::collections::HashMap;

#[test]
fn is_field_name_token() {
    let rows = [
        ("TK-1", "Host", true),
        ("TK-2", "", false),
        ("TK-3", "Ho st", false),
        ("TK-4", "Ho\tst", false),
        ("TK-5", "Host\u{0301}", false),
        ("TK-6", "X-a!#$%&'*+-.^_`|~09", true),
        ("TK-7", "\u{212A}", false),
        ("TK-8", "Ho(st", false),
        ("TK-9", "X-\u{007F}", false),
    ];
    for (id, name, expected) in rows {
        assert_eq!(HTTPRequest::is_field_name_token(name), expected, "{id}");
    }
}

#[test]
fn invalid_field_names_are_refused() {
    let rows = [
        ("VTN-1", "Host \u{0301}:x"),
        ("VTN-2", "Ho st: x"),
        ("VTN-3", "Ho\tst: x"),
        ("VTN-4", "Ho\"st: x"),
        ("VTN-5", "Ho(st: x"),
        ("VTN-6", "\u{0301}Host: x"),
        ("VTN-7", "Host\u{0301}: x"),
        ("VTN-8", "X-\u{007F}: v"),
        ("V18-1", "\u{212A}-Id: v"),
        ("V18-2", "\u{00C9}Tag: v"),
        ("V18-3", "X-\u{0130}D: v"),
        ("VTN-9", "\u{00A0}X-Name\u{3000}: v"),
    ];
    for (id, line) in rows {
        let raw = format!("GET / HTTP/1.1\r\n{line}\r\n\r\n");
        assert_eq!(read_request(raw.as_bytes()), None, "{id}");
    }
}

#[test]
fn token_field_name_is_accepted() {
    let request = read_request(b"GET / HTTP/1.1\r\nX-a!#$%&'*+-.^_`|~09: v\r\n\r\n").expect("VTN-10");
    let expected = HashMap::from([("x-a!#$%&'*+-.^_`|~09".to_string(), "v".to_string())]);
    assert_eq!(request.headers, expected, "VTN-10");
}
