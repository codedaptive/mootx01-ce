// codechi:test zit
use loopback_http::{ContentLength, HTTPHeadRefusal, HTTPReadOutcome, HTTPRequest};

#[test]
fn header_ows_members() {
    let rows: [(char, bool); 8] = [
        (' ', true),
        ('\t', true),
        ('\u{00A0}', false),
        ('\u{3000}', false),
        ('\n', false),
        ('\r', false),
        ('\u{000B}', false),
        ('\u{000C}', false),
    ];
    for (scalar, expected) in rows {
        assert_eq!(HTTPRequest::HEADER_OWS.contains(&scalar), expected, "{scalar:?}");
    }
}

#[test]
fn content_length_is_public() {
    assert_eq!(ContentLength::parse(None), ContentLength::Absent);
    assert_eq!(ContentLength::parse(Some("5")), ContentLength::Length(5));
    assert_eq!(ContentLength::parse(Some("x")), ContentLength::Invalid);
}

#[test]
fn parse_head_is_public() {
    let HTTPReadOutcome::Request(request) = HTTPRequest::parse_head(b"GET / HTTP/1.1\r\n\r\n") else {
        panic!("expected request");
    };
    assert_eq!(request.method, "GET");
}

#[test]
fn typed_head_parsing_is_public() {
    let head: &[u8] = b"GET / HTTP/1.1\r\n\r\n";
    assert_eq!(HTTPRequest::parse_head_throwing(head).map(|r| r.method), Ok("GET".to_string()));
    assert_eq!(HTTPRequest::bare_line_break(head, false), None);
    let refusal = HTTPHeadRefusal::BareLF;
    assert_eq!(HTTPRequest::bare_line_break(b"\n", true), Some(refusal));
    assert_eq!(
        HTTPRequest::parse_head_throwing(b"GET / HTTP/1.1\nHost: x\r\n\r\n").err(),
        Some(refusal)
    );
}

#[test]
fn is_field_name_token_is_public() {
    assert!(HTTPRequest::is_field_name_token("Host"));
    assert!(!HTTPRequest::is_field_name_token("Ho st"));
}
